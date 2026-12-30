use acloud::db::{attempt, save};
use acloud::prelude::*;
use acloud::search;

const EMPTIED_AT_ONCE: i64 = 900;
const MOST_ROUNDS: usize = 60;

fn empty_some(room: &str, before: i64) -> Result<Option<i64>> {
    let next: Vec<(String, i64)> = acloud::db::statement(
        r#"SELECT "event", "position" FROM "said" WHERE "room" = $1 AND "kind" = 'message'
            AND "position" < $2 ORDER BY "position" DESC LIMIT $3"#,
    )
    .bind(room.to_owned())
    .bind(before)
    .bind(EMPTIED_AT_ONCE)
    .rows()?;
    let last = next.last().map(|(_, position)| *position);
    let events: Vec<String> = next.into_iter().map(|(event, _)| event).collect();
    if last.is_some() {
        search::remove(&events)?;
    }
    Ok(last)
}

pub fn emptied(room: &str) -> Result<bool> {
    let mut before = i64::MAX;
    for _ in 0..MOST_ROUNDS {
        let Some(last) = attempt(|| empty_some(room, before))? else {
            return Ok(true);
        };
        before = last;
        save()?;
    }
    Ok(false)
}
