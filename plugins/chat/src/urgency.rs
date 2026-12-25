use std::collections::HashMap;

use acloud::prelude::*;

use crate::tables::Urgency;

const LEVELS: [&str; 3] = ["important", "urgent", "announcement"];
const MOST: i64 = 5000;

pub fn known(level: &str) -> Result<()> {
    if level.is_empty() || LEVELS.contains(&level) {
        return Ok(());
    }
    Err(Error::invalid("problem.level"))
}

pub fn mark(room: &str, events: &[String], level: &str) -> Result<()> {
    if level.is_empty() || events.is_empty() {
        return Ok(());
    }
    acloud::db::statement(
        r#"INSERT INTO "urgency" ("event", "room", "level")
            SELECT value, $2, $3 FROM jsonb_array_elements_text($1::jsonb)
            ON CONFLICT ("event") DO NOTHING"#,
    )
    .bind(Json(events.to_vec()))
    .bind(room.to_owned())
    .bind(level.to_owned())
    .execute()
    .map(drop)
}

pub fn forget(event: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "urgency" WHERE "event" = $1"#)
        .bind(event.to_owned())
        .execute()
        .map(drop)
}

pub fn of_room(room: &str) -> Result<HashMap<String, String>> {
    let found: Vec<(String, String)> = acloud::db::statement(
        r#"SELECT "event", "level" FROM "urgency" WHERE "room" = $1 ORDER BY "id" DESC LIMIT $2"#,
    )
    .bind(room.to_owned())
    .bind(MOST)
    .rows()?;
    Ok(found.into_iter().collect())
}

pub fn of_events(events: &[String]) -> Result<HashMap<String, String>> {
    if events.is_empty() {
        return Ok(HashMap::new());
    }
    let found = Urgency::query()
        .filter(Urgency::EVENT.is_in(events.iter().cloned()))
        .all()?;
    Ok(found
        .into_iter()
        .map(|mark| (mark.event, mark.level))
        .collect())
}
