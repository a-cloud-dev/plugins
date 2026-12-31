use acloud::db::statement;
use acloud::prelude::*;

use super::folders::DRAFTS;
use super::shift::remove;
use super::turn::Turn;

const AT_ONCE: i64 = 200;

pub fn forget_drafts(person: &str) -> Result<Vec<i64>> {
    let turn = Turn::take(person)?;
    let some = statement(
        "SELECT DISTINCT p.letter FROM slot p JOIN shelf s ON s.id = p.folder
         WHERE s.person = $1 AND (p.draft OR s.kind = $2) ORDER BY p.letter LIMIT $3",
    )
    .bind(person.to_owned())
    .bind(DRAFTS.to_owned())
    .bind(AT_ONCE)
    .rows::<(i64,)>()?;
    let some: Vec<i64> = some.into_iter().map(|(id,)| id).collect();
    if !some.is_empty() {
        remove(&turn, &some)?;
    }
    Ok(some)
}

pub fn clear(person: &str) -> Result<Vec<i64>> {
    let turn = Turn::take(person)?;
    let some = statement("SELECT id FROM letter WHERE person = $1 ORDER BY id LIMIT $2")
        .bind(person.to_owned())
        .bind(AT_ONCE)
        .rows::<(i64,)>()?;
    if !some.is_empty() {
        let some: Vec<i64> = some.into_iter().map(|(id,)| id).collect();
        remove(&turn, &some)?;
        return Ok(some);
    }
    for text in [
        "DELETE FROM parcel WHERE person = $1",
        "DELETE FROM manner WHERE person = $1",
        "DELETE FROM replied WHERE person = $1",
        "DELETE FROM rule WHERE person = $1",
        "DELETE FROM shelf WHERE person = $1",
        "DELETE FROM head WHERE person = $1",
        "DELETE FROM tag WHERE person = $1",
        "DELETE FROM talk WHERE person = $1",
        "DELETE FROM address WHERE person = $1",
        "DELETE FROM ledger WHERE person = $1",
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(Vec::new())
}
