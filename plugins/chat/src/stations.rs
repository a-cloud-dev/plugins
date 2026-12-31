use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::context::shortened;
use crate::programs;

const MOST: i64 = 20;
const LONGEST_LABEL: usize = 80;
const UNUSED_SECONDS: i64 = 90 * 86_400;
const ENDED_AT_ONCE: i64 = 1_000;
const START: &str = "PAGE";

#[derive(Table)]
#[table(unique(person, device))]
pub struct Station {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub device: String,
    pub label: String,
    pub since: Timestamp,
    #[index]
    pub seen_at: Timestamp,
    pub ended: bool,
}

#[data]
pub struct StationView {
    pub device: String,
    pub label: String,
    pub since: Timestamp,
    pub seen_at: Timestamp,
}

fn named(device: &str) -> Result<()> {
    let rest = device.strip_prefix(START).unwrap_or_default();
    let is_fit =
        (8..=32).contains(&rest.len()) && rest.bytes().all(|one| one.is_ascii_alphanumeric());
    is_fit
        .then_some(())
        .ok_or_else(|| Error::invalid("problem.state"))
}

fn found(person: &str, device: &str) -> Result<Option<Station>> {
    Station::query()
        .filter(Station::PERSON.eq(person))
        .filter(Station::DEVICE.eq(device))
        .first()
}

pub fn standing(person: &str, device: &str) -> Result<()> {
    named(device)?;
    match found(person, device)? {
        Some(one) if !one.ended => Ok(()),
        _ => Err(Error::invalid("problem.state")),
    }
}

pub fn arrives(person: &str, device: &str, label: &str) -> Result<bool> {
    named(device)?;
    let now = Timestamp::now();
    acloud::db::statement(
        r#"INSERT INTO "station" ("person", "device", "label", "since", "seen_at", "ended")
            VALUES ($1, $2, $3, $4, $4, false) ON CONFLICT ("person", "device")
            DO UPDATE SET "label" = excluded."label", "seen_at" = excluded."seen_at"
            WHERE NOT "station"."ended""#,
    )
    .bind(person.to_owned())
    .bind(device.to_owned())
    .bind(shortened(label, LONGEST_LABEL))
    .bind(now)
    .execute()?;
    if found(person, device)?.is_none_or(|one| one.ended) {
        return Ok(false);
    }
    let surplus: Vec<(String, String)> = acloud::db::statement(
        r#"SELECT "person", "device" FROM "station" WHERE "person" = $1 AND NOT "ended"
            ORDER BY "seen_at" DESC, "id" DESC OFFSET $2"#,
    )
    .bind(person.to_owned())
    .bind(MOST)
    .rows()?;
    leave(surplus)?;
    Ok(true)
}

fn leave(stations: Vec<(String, String)>) -> Result<()> {
    for (person, device) in stations {
        acloud::db::statement(
            r#"UPDATE "station" SET "ended" = true WHERE "person" = $1 AND "device" = $2"#,
        )
        .bind(person.clone())
        .bind(device.clone())
        .execute()?;
        programs::drop_device(&person, &device)?;
    }
    Ok(())
}

pub fn list(person: &str) -> Result<Vec<StationView>> {
    let all = Station::query()
        .filter(Station::PERSON.eq(person))
        .filter(Station::ENDED.eq(false))
        .order_by_desc("seen_at")
        .all()?;
    let shown = all.into_iter().map(|one| StationView {
        device: one.device,
        label: one.label,
        since: one.since,
        seen_at: one.seen_at,
    });
    Ok(shown.collect())
}

pub fn end(person: &str, device: &str) -> Result<()> {
    let one = found(person, device)?.ok_or_else(Error::not_found)?;
    leave(vec![(one.person, one.device)])
}

pub fn begin_anew(person: &str) -> Result<()> {
    let all = list(person)?.into_iter();
    leave(all.map(|one| (person.to_owned(), one.device)).collect())?;
    programs::drop_identity(person, crate::sealing::SECRETS)
}

pub fn tidy() -> Result<()> {
    let limit = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - UNUSED_SECONDS);
    let mut unused: Vec<(String, String)> = acloud::db::statement(
        r#"SELECT "person", "device" FROM "station" WHERE "seen_at" < $1 AND NOT "ended"
            ORDER BY "seen_at" LIMIT $2"#,
    )
    .bind(limit)
    .bind(ENDED_AT_ONCE)
    .rows()?;
    let people: BTreeSet<String> = unused.iter().map(|(person, _)| person.clone()).collect();
    let away = crate::departed::away(&Vec::from_iter(people))?;
    acloud::db::statement(
        r#"UPDATE "station" SET "seen_at" = $2 WHERE NOT "ended"
            AND "person" IN (SELECT jsonb_array_elements_text($1::jsonb))"#,
    )
    .bind(Json(away.clone()))
    .bind(Timestamp::now())
    .execute()?;
    unused.retain(|(person, _)| !away.contains(person));
    leave(unused)
}

pub fn forget(person: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "station" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()
        .map(drop)
}
