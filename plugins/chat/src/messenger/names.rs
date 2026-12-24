use acloud::prelude::*;

use crate::context::Caller;

pub fn of(people: &[String]) -> Result<Vec<(String, String)>> {
    let found = acloud::people(people)?;
    if found.len() < people.len() {
        return Err(Error::not_found());
    }
    Ok(found
        .into_iter()
        .map(|person| (person.id, person.name))
        .collect())
}

pub fn keep(caller: &Caller) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "membership" SET "name" = $2 WHERE "person" = $1 AND "name" <> $2"#,
    )
    .bind(caller.id.clone())
    .bind(caller.name.clone())
    .execute()
    .map(drop)
}
