use std::collections::{HashMap, HashSet};

use acloud::db;
use acloud::prelude::*;
use acloud::search;

use super::events::{Head, of_names, of_uids};
use super::facts::{self, Facts};
use super::fault::Outcome;
use super::reach::plain_name;
use super::roles::Sight;
use super::tables::{Event, NewEvent};
use super::write::{advance, finish, row, whole};
use super::{Access, LARGEST_EVENT, MOST_EVENTS, check_name, trash};
use crate::find;
use crate::ical::Skipped;

#[derive(Default)]
pub struct TakenIn {
    pub added: usize,
    pub updated: usize,
    pub skipped: Skipped,
}

struct Wanted<'a> {
    facts: Facts,
    data: &'a str,
}

fn readable<'a>(all: &[&'a str]) -> (Vec<Wanted<'a>>, Skipped) {
    let mut seen = HashSet::new();
    let fitting = all.iter().filter(|data| data.len() <= LARGEST_EVENT);
    let large = all.len() - fitting.clone().count();
    let wanted: Vec<Wanted<'_>> = fitting
        .filter_map(|data| {
            let facts = facts::read(data).ok()?;
            Some(Wanted { facts, data })
        })
        .filter(|one| seen.insert(one.facts.uid.clone()))
        .collect();
    let skipped = Skipped {
        large,
        broken: all.len() - large - wanted.len(),
        ..Skipped::default()
    };
    (wanted, skipped)
}

fn held(access: &Access, wanted: &[Wanted<'_>]) -> Result<HashMap<String, Head>> {
    let uids: Vec<String> = wanted.iter().map(|one| one.facts.uid.clone()).collect();
    let heads = of_uids(access, &uids)?.into_iter();
    Ok(heads.map(|head| (head.uid.clone(), head)).collect())
}

fn room(access: &Access) -> Result<usize> {
    let count = Event::query()
        .filter(Event::CALENDAR.eq(access.calendar.id))
        .count()?;
    Ok(usize::try_from(MOST_EVENTS - count).unwrap_or(0))
}

fn taken_names(access: &Access, wanted: &[Wanted<'_>]) -> Result<HashSet<String>> {
    let names: Vec<String> = wanted
        .iter()
        .map(|one| plain_name(&one.facts.uid))
        .collect();
    let heads = of_names(access.calendar.id, &names)?;
    Ok(heads.into_iter().map(|head| head.name).collect())
}

pub(super) fn drop_old(ids: Vec<Id>) -> Result<()> {
    if ids.is_empty() {
        return Ok(());
    }
    db::statement(
        r#"DELETE FROM "event" WHERE "id" IN (SELECT jsonb_array_elements_text($1)::bigint)"#,
    )
    .bind(Json(ids))
    .execute()
    .map(drop)
}

fn recall(calendar: Id, names: Vec<String>) -> Result<()> {
    db::statement(
        r#"DELETE FROM "gone" WHERE "calendar" = $1
             AND "name" IN (SELECT jsonb_array_elements_text($2))"#,
    )
    .bind(calendar)
    .bind(Json(names))
    .execute()
    .map(drop)
}

fn close(calendar: Id, rows: &[NewEvent]) -> Result<()> {
    let closed: Vec<String> = rows
        .iter()
        .filter(|row| row.class != "PUBLIC")
        .map(|row| find::entry_id(calendar, &row.name))
        .collect();
    if closed.is_empty() {
        return Ok(());
    }
    search::remove(&closed)
}

pub fn take_in(access: &Access, all: &[&str]) -> Outcome<TakenIn> {
    access.require_write()?;
    put_all(access, all)
}

pub(super) fn put_all(access: &Access, all: &[&str]) -> Outcome<TakenIn> {
    let (mut wanted, mut skipped) = readable(all);
    let read = wanted.len();
    wanted.retain(|one| access.calendar.takes(one.facts.kind));
    skipped.other = read - wanted.len();
    let calendar = access.calendar.id;
    whole(|| {
        let seq = advance(calendar)?;
        let known = held(access, &wanted)?;
        let mut room = room(access)?;
        wanted.retain(|one| match known.get(&one.facts.uid) {
            Some(head) => {
                let is_free = access.role.sight(&head.class) == Sight::Full;
                skipped.hidden += usize::from(!is_free);
                is_free
            }
            None if room == 0 => {
                skipped.full += 1;
                false
            }
            None => {
                room -= 1;
                true
            }
        });
        let mut names = taken_names(access, &wanted)?;
        let mut old = Vec::new();
        let mut rows: Vec<NewEvent> = Vec::with_capacity(wanted.len());
        let texts: Vec<&str> = wanted.iter().map(|one| one.data).collect();
        for Wanted { facts, data } in wanted {
            let name = if let Some(head) = known.get(&facts.uid) {
                old.push(head.id);
                head.name.clone()
            } else {
                let plain = plain_name(&facts.uid);
                let is_good = plain.len() > ".ics".len() && check_name(&plain).is_ok();
                if is_good && names.insert(plain.clone()) {
                    plain
                } else {
                    format!("{}.ics", Uuid::random())
                }
            };
            rows.push(row(calendar, &name, facts, seq, data));
        }
        let updated = old.len();
        let kept = rows.len();
        drop_old(old)?;
        close(calendar, &rows)?;
        recall(calendar, rows.iter().map(|one| one.name.clone()).collect())?;
        trash::take_back(calendar, rows.iter().map(|one| one.uid.clone()).collect())?;
        let stored = Event::insert_all(rows)?;
        for (event, data) in stored.iter().zip(texts) {
            finish(event.id, data)?;
        }
        Ok(TakenIn {
            added: kept - updated,
            updated,
            skipped,
        })
    })
}
