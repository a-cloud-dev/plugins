use std::io::Read;
use std::time::Duration;

use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::atlas;
use crate::content::Content;
use crate::fold::fold;
use crate::glance;
use crate::open;
use crate::reading::{self, Facts};
use crate::sources;
use crate::tables::Photo;
use crate::walking;

const CLAIM: Duration = Duration::from_secs(120);
const AT_ONCE: i64 = 20;
const MOST_TRIES: i32 = 3;
const AT_NIGHT: i64 = 500;
const LARGEST: i64 = 256 * 1024 * 1024;

pub fn claim() -> Result<Vec<i64>> {
    let now = Timestamp::now();
    let taken: Vec<(i64, String, String)> = statement(
        r#"UPDATE "photo" SET "due" = $1, "tries" = "tries" + 1,
                  "state" = CASE WHEN "tries" >= $4 THEN 'odd' ELSE "state" END
           WHERE "id" IN (SELECT "id" FROM "photo" WHERE "state" = 'new' AND "gone" IS NULL AND "due" <= $2
                          ORDER BY "due", "id" LIMIT $3 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "person", "file""#,
    )
    .bind(now.plus(CLAIM))
    .bind(now)
    .bind(AT_ONCE)
    .bind(MOST_TRIES)
    .rows()?;
    open::for_owners(taken)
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
    if photo.size > LARGEST {
        keep(&photo, None)?;
        return Ok(false);
    }
    let content = match files::open(&photo.file) {
        Ok(content) => content,
        Err(error) if walking::is_gone(&error) => {
            hide(&photo.file)?;
            return Ok(false);
        }
        Err(error) => return Err(error),
    };
    let facts = seen(&photo.media_type, &content)?;
    let is_seen = facts.as_ref().is_none_or(|facts| facts.glance.is_some());
    keep(&photo, facts)?;
    Ok(!is_seen && glance::is_worth_a_look(&photo.media_type, photo.size))
}

fn seen(media_type: &str, blob: &Blob) -> Result<Option<Facts>> {
    let mut content = Content::of(blob);
    let facts = reading::facts(media_type, &mut content);
    match content.failure() {
        Some(error) => Err(error),
        None => Ok(facts.ok()),
    }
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

pub fn hide_from(person: &str, file: &str) -> Result<()> {
    statement(
        r#"UPDATE "photo" SET "gone" = now()
           WHERE "gone" IS NULL AND "person" = $1 AND "file" = $2"#,
    )
    .bind(person.to_owned())
    .bind(file.to_owned())
    .execute()?;
    Ok(())
}

pub fn hide(file: &str) -> Result<()> {
    statement(r#"UPDATE "photo" SET "gone" = now() WHERE "gone" IS NULL AND "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use acloud::files;
    use acloud::testing::TestApp;

    use super::seen;

    #[test]
    fn a_failure_of_the_storage_is_no_broken_picture() -> acloud::Result<()> {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
        app.sign_in("1", "Ada");
        let beach = include_bytes!("../tests/pictures/beach.jpg");
        let good = app.stand_ins().add_file(None, "beach.jpg", beach);
        let broken = app.stand_ins().add_file(None, "broken.jpg", b"no picture");
        for file in [&good, &broken] {
            app.stand_ins().give_file("1", file, false);
        }
        let read = |id: &str| seen("image/jpeg", &files::open(id)?);
        assert!(app.run(|| read(&good))?.is_some());
        assert!(app.run(|| read(&broken))?.is_none());

        let lost = app.run(|| files::open(&good))?;
        assert!(app.run(|| seen("image/jpeg", &lost)).is_err());
        Ok(())
    }
}
