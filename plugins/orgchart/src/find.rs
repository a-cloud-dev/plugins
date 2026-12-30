use std::collections::BTreeMap;

use acloud::db;
use acloud::prelude::*;
use acloud::search::{self, Batch, Entry};

use crate::columns;
use crate::hooks::work;
use crate::state::{self, Look, Looks};
use crate::tables::{Chart, Seat};
use crate::write::Wanted;

const AT_ONCE: usize = 100;
const MOST_TITLE: usize = 300;
const MOST_BYTES: usize = 400_000;
const MOST_NOW: usize = 300;
const NEXT: &str = r#"SELECT "id" FROM "seat" WHERE "chart" = $1 AND "id" > $2
    ORDER BY "id" LIMIT 300"#;

#[data]
pub struct Walk {
    pub chart: i64,
    pub after: i64,
}

fn key(seat: i64) -> String {
    format!("seat-{seat}")
}

pub fn path(chart: Id, seat: i64) -> String {
    format!("/c/{chart}?at={seat}")
}

fn within(mut text: String, most: usize) -> String {
    text.truncate(text.floor_char_boundary(most));
    text
}

fn size(entry: &Entry) -> usize {
    entry.title.len() + entry.text.len() + entry.path.len() + 200
}

fn fitting(entries: &[Entry]) -> usize {
    let mut room = MOST_BYTES;
    let sizes = entries.iter().map(size);
    let fit = sizes.take_while(|size| {
        let is_in = *size <= room;
        room = room.saturating_sub(*size);
        is_in
    });
    fit.count().max(1)
}

fn entry(chart: &Chart, seat: i64, look: &Look) -> Entry {
    let is_hidden = chart.hidden.iter().any(|field| field == "place");
    let place = if is_hidden { "" } else { columns::place(look) };
    let roles = look.roles.join(", ");
    let words = [&look.title, &look.department, place, &roles];
    let words: Vec<&str> = words.into_iter().filter(|word| !word.is_empty()).collect();
    Entry {
        id: key(seat),
        about: vec![Subject::from(chart)],
        title: within(look.label(), MOST_TITLE),
        text: words.join(" · "),
        path: path(chart.id, seat),
        changed_at: Timestamp::now(),
    }
}

pub fn changed(chart: &Chart, after: &[Wanted]) -> Result<()> {
    if after.len() > MOST_NOW {
        return again(chart);
    }
    write(chart, after.iter().map(|one| (&one.seat, &one.look)))
}

pub fn renew(chart: &Chart, looks: &Looks) -> Result<()> {
    write(chart, looks.iter())
}

fn write<'a>(chart: &Chart, after: impl Iterator<Item = (&'a i64, &'a Look)>) -> Result<()> {
    let (gone, kept): (Vec<_>, Vec<_>) = after.partition(|(_, look)| look.gone);
    let entries: Vec<Entry> = kept
        .into_iter()
        .map(|(seat, look)| entry(chart, *seat, look))
        .collect();
    for part in entries.chunks(AT_ONCE) {
        let mut rest = part;
        while !rest.is_empty() {
            let (now, later) = rest.split_at(fitting(rest));
            search::put(now)?;
            rest = later;
        }
    }
    let gone: Vec<String> = gone.into_iter().map(|(seat, _)| key(*seat)).collect();
    for part in gone.chunks(AT_ONCE) {
        search::remove(part)?;
    }
    Ok(())
}

pub fn everything(after: Option<String>, limit: u32) -> Result<Batch> {
    let after: i64 = after.and_then(|text| text.parse().ok()).unwrap_or(0);
    let limit = limit.clamp(1, Page::MAX_LIMIT);
    let seats = Seat::query()
        .filter(Seat::ID.gt(Id::from(after)))
        .filter(Seat::GONE.eq(false))
        .order_by("id")
        .page(Page { offset: 0, limit })
        .all()?;
    let mut next = seats
        .last()
        .filter(|_| seats.len() == limit as usize)
        .map(|seat| seat.id.to_string());
    let mut charts: Vec<Id> = seats.iter().map(|seat| seat.chart).collect();
    charts.sort_unstable();
    charts.dedup();
    let mut found: BTreeMap<i64, Entry> = BTreeMap::new();
    for id in charts {
        let chart = Chart::get(id)?;
        let ids = seats.iter().filter(|seat| seat.chart == id);
        let ids: Vec<i64> = ids.map(|seat| seat.id.get()).collect();
        for (seat, look) in state::some(id, &ids)? {
            found.insert(seat, entry(&chart, seat, &look));
        }
    }
    let ids: Vec<i64> = found.keys().copied().collect();
    let mut entries: Vec<Entry> = found.into_values().collect();
    let fit = fitting(&entries);
    if fit < entries.len() {
        entries.truncate(fit);
        next = ids.get(fit - 1).map(i64::to_string);
    }
    Ok(Batch { entries, next })
}

pub fn again(chart: &Chart) -> Result<()> {
    walk_from(chart.id.get(), 0)
}

fn walk_from(chart: i64, after: i64) -> Result<()> {
    work::FIND
        .key(format!("find-{chart}-{after}"))
        .enqueue(&Walk { chart, after })
}

pub fn walk(from: &Walk) -> Result<()> {
    let found = Chart::query().filter(Chart::ID.eq(Id::from(from.chart)));
    let Some(chart) = found.first()? else {
        return Ok(());
    };
    let rows: Vec<(Id,)> = db::statement(NEXT).bind(chart.id).bind(from.after).rows()?;
    let ids: Vec<i64> = rows.into_iter().map(|(id,)| id.get()).collect();
    let Some(last) = ids.last() else {
        return Ok(());
    };
    renew(&chart, &state::some(chart.id, &ids)?)?;
    walk_from(from.chart, *last)
}
