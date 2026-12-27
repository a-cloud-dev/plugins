use std::collections::{HashMap, HashSet};

use acloud::db;
use acloud::prelude::*;
use md5::{Digest, Md5};

use super::events::all;
use super::fault::{Fault, Outcome};
use super::many::{drop_old, put_all};
use super::tables::{Feed, NewFeed};
use super::write::{advance, forget_all, whole};
use super::{Access, Calendar, by_id, now, tell};
use crate::ical::Entry;

pub use super::tables::Feed as Fed;

const LOOKED_AT_ONCE: i64 = 30;
const PUT_AT_ONCE: usize = 100;
const DROPPED_AT_ONCE: usize = 1_000;

fn hash(data: &str) -> String {
    let sum = Md5::digest(data.as_bytes());
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn feed(calendar: &str, address: &str, language: &str, due: i64) -> Outcome<Fed> {
    let calendar = by_id(calendar)?.calendar.id;
    db::statement(r#"UPDATE "calendar" SET "fed" = true WHERE "id" = $1"#)
        .bind(calendar)
        .execute()?;
    Ok(Feed::insert(NewFeed {
        calendar,
        address: address.to_owned(),
        language: language.to_owned(),
        body: String::new(),
        place: 0,
        failed: String::new(),
        read: now(),
        due,
    })?)
}

pub fn feed_of(calendar: &str) -> Result<Option<Fed>> {
    let id: Id = calendar.parse().map_err(|_| Error::not_found())?;
    Feed::query().filter(Feed::CALENDAR.eq(id)).first()
}

pub fn my_feed(calendar: &str) -> Outcome<Fed> {
    if by_id(calendar)?.calendar.owner != me()?.id {
        return Err(Fault::NotFound);
    }
    feed_of(calendar)?.ok_or(Fault::NotFound)
}

pub fn feeds(calendars: Vec<Id>) -> Result<Vec<Fed>> {
    Feed::query().filter(Feed::CALENDAR.is_in(calendars)).all()
}

pub fn due_feeds(until: i64, next: i64) -> Result<Vec<Id>> {
    let found = db::statement(
        r#"UPDATE "feed" SET "due" = $2 WHERE "id" IN
             (SELECT "id" FROM "feed" WHERE "due" <= $1 ORDER BY "due" LIMIT $3)
           RETURNING "calendar""#,
    )
    .bind(until)
    .bind(next)
    .bind(LOOKED_AT_ONCE)
    .rows::<(Id,)>()?;
    Ok(found.into_iter().map(|(calendar,)| calendar).collect())
}

pub fn fed_at(feed: &Fed) -> Outcome<()> {
    db::statement(r#"UPDATE "feed" SET "body" = $2, "place" = $3 WHERE "id" = $1"#)
        .bind(feed.id)
        .bind(feed.body.clone())
        .bind(feed.place)
        .execute()?;
    Ok(())
}

pub fn fed_read(feed: &Fed, due: i64) -> Outcome<()> {
    db::statement(r#"UPDATE "feed" SET "read" = $2, "due" = $3, "failed" = '' WHERE "id" = $1"#)
        .bind(feed.id)
        .bind(now())
        .bind(due)
        .execute()?;
    Ok(())
}

pub fn fed_failed(feed: &Fed, failed: &str, due: i64) -> Outcome<()> {
    db::statement(r#"UPDATE "feed" SET "failed" = $2, "due" = $3 WHERE "id" = $1"#)
        .bind(feed.id)
        .bind(failed.to_owned())
        .bind(due)
        .execute()?;
    Ok(())
}

fn known(calendar: Id, uids: Vec<&str>) -> Result<HashMap<String, String>> {
    let rows = db::statement(
        r#"SELECT "uid", md5("data") FROM "event" WHERE "calendar" = $1
             AND "uid" IN (SELECT jsonb_array_elements_text($2))"#,
    )
    .bind(calendar)
    .bind(Json(
        uids.into_iter().map(str::to_owned).collect::<Vec<_>>(),
    ))
    .rows::<(String, String)>()?;
    Ok(rows.into_iter().collect())
}

pub fn follow(feed: &Fed, entries: &[Entry]) -> Outcome<()> {
    let calendar = Calendar::find(feed.calendar)?.ok_or(Fault::NotFound)?;
    let access = Access::own(calendar);
    let uids = entries.iter().map(|entry| entry.uid.as_str()).collect();
    let known = known(access.calendar.id, uids)?;
    let new: Vec<&str> = entries
        .iter()
        .filter(|entry| known.get(&entry.uid) != Some(&hash(&entry.data)))
        .map(|entry| entry.data.as_str())
        .collect();
    let mut taken = 0;
    for part in new.chunks(PUT_AT_ONCE) {
        let done = put_all(&access, part)?;
        taken += done.added + done.updated;
    }
    if taken > 0 {
        tell(&access.calendar)?;
    }
    Ok(())
}

pub fn drop_others(feed: &Fed, uids: Vec<String>) -> Outcome<()> {
    let calendar = Calendar::find(feed.calendar)?.ok_or(Fault::NotFound)?;
    let access = Access::own(calendar);
    let named: HashSet<String> = uids.into_iter().collect();
    let mut gone = all(&access)?;
    gone.retain(|head| !named.contains(&head.uid));
    if gone.is_empty() {
        return Ok(());
    }
    let calendar = &access.calendar;
    whole(|| {
        let seq = advance(calendar.id)?;
        for part in gone.chunks(DROPPED_AT_ONCE) {
            let names = part.iter().map(|head| head.name.clone()).collect();
            forget_all(calendar.id, names, seq)?;
            drop_old(part.iter().map(|head| head.id).collect())?;
        }
        Ok(())
    })?;
    tell(calendar)
}
