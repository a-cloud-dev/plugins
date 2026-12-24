use acloud::db;
use acloud::prelude::*;

use crate::ical;
use crate::tables::Reached;

const MOST: usize = 50;

pub fn remember(addresses: &[String]) -> Result<()> {
    let known: Vec<String> = addresses
        .iter()
        .map(|address| address.trim().to_lowercase())
        .collect();
    if known.len() > MOST || !known.iter().all(|address| ical::is_mail(address)) {
        return Err(Error::invalid("give up to 50 mail addresses"));
    }
    db::statement(
        r#"INSERT INTO "reached" ("person", "addresses") VALUES ($1, $2)
           ON CONFLICT ("person") DO UPDATE SET "addresses" = excluded."addresses""#,
    )
    .bind(me()?.id)
    .bind(Json(known))
    .execute()
    .map(drop)
}

pub fn mine() -> Result<Vec<String>> {
    let found = Reached::query()
        .filter(Reached::PERSON.eq(me()?.id))
        .first()?;
    Ok(found.map(|held| held.addresses.0).unwrap_or_default())
}

pub fn forget(person: &str) -> Result<()> {
    db::statement(r#"DELETE FROM "reached" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()
        .map(drop)
}
