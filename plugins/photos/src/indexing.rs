use std::io::Read;
use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::atlas;
use crate::content::Content;
use crate::fold::fold;
use crate::glance;
use crate::grouping;
use crate::reading::{self, Facts};
use crate::sources;
use crate::tables::Photo;
use crate::walking;

const CLAIM: Duration = Duration::from_secs(120);
const AT_ONCE: i64 = 20;
const MOST_TRIES: i32 = 3;
const AT_NIGHT: i64 = 500;

pub fn claim() -> Result<Vec<i64>> {
    let now = Timestamp::now();
    let taken: Vec<(i64,)> = statement(
        r#"UPDATE "photo" SET "due" = $1, "tries" = "tries" + 1,
                  "state" = CASE WHEN "tries" >= $4 THEN 'odd' ELSE "state" END
           WHERE "id" IN (SELECT "id" FROM "photo" WHERE "state" = 'new' AND "gone" IS NULL AND "due" <= $2
                          ORDER BY "due", "id" LIMIT $3 FOR UPDATE SKIP LOCKED)
           RETURNING "id""#,
    )
    .bind(now.plus(CLAIM))
    .bind(now)
    .bind(AT_ONCE)
    .bind(MOST_TRIES)
    .rows()?;
    Ok(taken.into_iter().map(|(id,)| id).collect())
}

pub fn put_back() -> Result<()> {
    statement(
        r#"UPDATE "photo" SET "state" = 'new', "tries" = $1, "due" = $2
           WHERE "id" IN (SELECT "id" FROM "photo" WHERE "state" = 'odd' AND "tries" > $1
                          AND "due" <= $2 ORDER BY "due", "id" LIMIT $3)"#,
    )
    .bind(MOST_TRIES - 1)
    .bind(Timestamp::now())
    .bind(AT_NIGHT)
    .execute()?;
    Ok(())
}

pub fn tell(ids: Vec<i64>) -> Result<()> {
    let people: Vec<(String,)> = statement(
        r#"SELECT DISTINCT "person" FROM "photo"
           WHERE "id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))"#,
    )
    .bind(Json(ids))
    .rows()?;
    let people: Vec<Subject> = people.iter().map(|(id,)| sources::subject(id)).collect();
    acloud::live::changed_all(&people)
}

pub fn read(id: i64) -> Result<bool> {
    let Some(photo) = Photo::query().filter(Photo::ID.eq(id)).first()? else {
        return Ok(false);
    };
    if photo.state != "new" {
        return Ok(false);
    }
    let content = match files::open(&photo.file) {
        Ok(content) => content,
        Err(error) if walking::is_gone(&error) => {
            hide(&photo.file)?;
            return Ok(false);
        }
        Err(_) => {
            keep(&photo, None)?;
            return Ok(false);
        }
    };
    let facts = reading::facts(&photo.media_type, &mut Content::of(&content)).ok();
    let is_seen = facts.as_ref().is_none_or(|facts| facts.glance.is_some());
    keep(&photo, facts)?;
    Ok(!is_seen && glance::is_worth_a_look(&photo.media_type, photo.size))
}

pub fn glance(id: i64) -> Result<()> {
    let Some(photo) = Photo::query().filter(Photo::ID.eq(id)).first()? else {
        return Ok(());
    };
    let mut content = Vec::new();
    Content::of(&files::open(&photo.file)?).read_to_end(&mut content)?;
    let Some(glance) = glance::from_whole(&content) else {
        return Ok(());
    };
    statement(r#"UPDATE "photo" SET "glance" = $1 WHERE "id" = $2 AND "version" = $3"#)
        .bind(glance)
        .bind(photo.id)
        .bind(photo.version)
        .execute()?;
    Ok(())
}

fn keep(photo: &Photo, facts: Option<Facts>) -> Result<()> {
    let state = if facts.is_some() { "read" } else { "odd" };
    let facts = facts.unwrap_or_default();
    let spot = facts
        .place
        .and_then(|(latitude, longitude)| atlas::near(latitude, longitude));
    let spot = spot.unwrap_or_default();
    let words = [
        &facts.camera,
        &facts.lens,
        &spot.english,
        &spot.german,
        &spot.local,
    ]
    .map(|part| fold(part))
    .join("\n");
    statement(
        r#"UPDATE "photo" SET "state" = $1, "taken" = coalesce($2, "taken"), "width" = $3,
                  "height" = $4, "seconds" = $5, "camera" = $6, "lens" = $7, "exposure" = $8,
                  "latitude" = $9, "longitude" = $10, "glance" = $11,
                  "place" = $12, "place_de" = $13, "words" = $14,
                  "compared" = false, "print" = '', "sum" = '', "tries" = 0, "due" = $15
           WHERE "id" = $16 AND "version" = $17"#,
    )
    .bind(state.to_owned())
    .bind(facts.taken)
    .bind(facts.width)
    .bind(facts.height)
    .bind(facts.seconds)
    .bind(facts.camera)
    .bind(facts.lens)
    .bind(facts.exposure)
    .bind(facts.place.map(|(latitude, _)| latitude))
    .bind(facts.place.map(|(_, longitude)| longitude))
    .bind(facts.glance.unwrap_or_default())
    .bind(spot.english)
    .bind(spot.german)
    .bind(words)
    .bind(Timestamp::now())
    .bind(photo.id)
    .bind(photo.version.clone())
    .execute()?;
    Ok(())
}

pub fn hide_one(id: i64) -> Result<()> {
    statement(
        r#"UPDATE "photo" SET "gone" = now(), "tries" = 0 WHERE "gone" IS NULL AND "id" = $1"#,
    )
    .bind(id)
    .execute()?;
    Ok(())
}

pub fn hide(file: &str) -> Result<()> {
    statement(r#"UPDATE "photo" SET "gone" = now() WHERE "gone" IS NULL AND "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}

pub fn forget(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "photo" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    grouping::forget_empty()
}
