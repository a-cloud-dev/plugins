use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::content::Content;
use crate::reading::{self, Facts};
use crate::tables::Photo;
use crate::walking;

const CLAIM: Duration = Duration::from_secs(120);
const AT_ONCE: i64 = 20;
const MOST_TRIES: i32 = 3;

pub fn claim() -> Result<Vec<i64>> {
    let now = Timestamp::now();
    let taken: Vec<(i64,)> = statement(
        r#"UPDATE "photo" SET "due" = $1, "tries" = "tries" + 1,
                  "state" = CASE WHEN "tries" >= $4 THEN 'odd' ELSE "state" END
           WHERE "id" IN (SELECT "id" FROM "photo" WHERE "state" = 'new' AND "due" <= $2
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

pub fn read(id: i64) -> Result<()> {
    let Some(photo) = Photo::query().filter(Photo::ID.eq(id)).first()? else {
        return Ok(());
    };
    if photo.state != "new" {
        return Ok(());
    }
    let content = match files::open(&photo.file) {
        Ok(content) => content,
        Err(error) if walking::is_gone(&error) => return forget(&photo.file),
        Err(_) => return keep(&photo, None),
    };
    let facts = reading::facts(&photo.media_type, &mut Content::of(&content)).ok();
    keep(&photo, facts)
}

fn keep(photo: &Photo, facts: Option<Facts>) -> Result<()> {
    let state = if facts.is_some() { "read" } else { "odd" };
    let facts = facts.unwrap_or_default();
    statement(
        r#"UPDATE "photo" SET "state" = $1, "taken" = coalesce($2, "taken"), "width" = $3,
                  "height" = $4, "seconds" = $5, "camera" = $6, "lens" = $7, "exposure" = $8,
                  "latitude" = $9, "longitude" = $10
           WHERE "id" = $11 AND "version" = $12"#,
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
    .bind(photo.id)
    .bind(photo.version.clone())
    .execute()?;
    Ok(())
}

pub fn forget(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "photo" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}
