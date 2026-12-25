use std::collections::BTreeMap;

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

pub fn owners(addresses: &[&str]) -> Result<BTreeMap<String, String>> {
    if addresses.is_empty() {
        return Ok(BTreeMap::new());
    }
    let asked: Vec<String> = addresses.iter().map(|one| one.to_lowercase()).collect();
    let found = db::statement(
        r#"SELECT "id", "person", "addresses" FROM "reached"
           WHERE "addresses" ?| ARRAY(SELECT jsonb_array_elements_text($1::jsonb))"#,
    )
    .bind(Json(asked.clone()))
    .rows::<Reached>()?;
    let owner = |address: String| {
        let mut claims = found
            .iter()
            .filter(|held| held.addresses.0.contains(&address));
        let first = claims.next()?.person.clone();
        claims.next().is_none().then_some((address, first))
    };
    Ok(asked.into_iter().filter_map(owner).collect())
}

pub fn forget(person: &str) -> Result<()> {
    db::statement(r#"DELETE FROM "reached" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()
        .map(drop)
}
