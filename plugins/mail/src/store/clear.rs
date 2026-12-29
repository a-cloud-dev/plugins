use acloud::db::statement;
use acloud::prelude::*;

use super::shift::remove;
use super::turn::Turn;

const AT_ONCE: i64 = 200;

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
        "DELETE FROM talk WHERE person = $1",
        "DELETE FROM address WHERE person = $1",
        "DELETE FROM ledger WHERE person = $1",
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    Ok(Vec::new())
}
