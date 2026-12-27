use std::collections::HashMap;

use acloud::ErrorKind;
use acloud::prelude::*;

use crate::calendars::CalendarView;
use crate::tables::Colour;

const COLORS: [&str; 8] = [
    "#3b7bd4", "#3d9a5b", "#d4940f", "#8a5cc6", "#c65a8c", "#2e9a92", "#dc7633", "#d4544e",
];

fn channels(color: &str) -> [i32; 3] {
    [1, 3, 5].map(|at| {
        let part = color.get(at..at + 2).unwrap_or_default();
        i32::from_str_radix(part, 16).unwrap_or_default()
    })
}

fn nearest(color: &str) -> &'static str {
    let wanted = channels(color);
    let distance = |known: &&str| -> i32 {
        let pairs = channels(known).into_iter().zip(wanted);
        pairs.map(|(one, other)| (one - other).pow(2)).sum()
    };
    COLORS.into_iter().min_by_key(distance).unwrap_or(COLORS[0])
}

fn chosen() -> Result<HashMap<String, String>> {
    let rows = Colour::query().filter(Colour::PERSON.eq(me()?.id)).all()?;
    Ok(rows
        .into_iter()
        .map(|row| (row.calendar.to_string(), row.color))
        .collect())
}

const KEEP: &str = r#"INSERT INTO "colour" ("person", "calendar", "color") VALUES ($1, $2, $3)
ON CONFLICT ("tenant", "person", "calendar") DO UPDATE SET "color" = "colour"."color"
RETURNING "color""#;

const CHOOSE: &str = r#"INSERT INTO "colour" ("person", "calendar", "color") VALUES ($1, $2, $3)
ON CONFLICT ("tenant", "person", "calendar") DO UPDATE SET "color" = excluded."color"
RETURNING "color""#;

fn put(statement: &'static str, calendar: &str, color: &str) -> Result<String> {
    let calendar: Id = calendar.parse().map_err(|_| Error::not_found())?;
    let held: Option<(String,)> = acloud::db::statement(statement)
        .bind(me()?.id)
        .bind(calendar)
        .bind(color.to_owned())
        .one()?;
    held.map(|(color,)| color).ok_or_else(Error::not_found)
}

pub fn choose(calendar: &str, color: &str) -> Result<()> {
    put(CHOOSE, calendar, color).map(|_| ())
}

/// Between the list and this row somebody may delete the calendar. The page is
/// then shown without a colour kept for it.
fn first_seen(calendar: &str, color: &str) -> Result<String> {
    match acloud::db::attempt(|| put(KEEP, calendar, color)) {
        Err(gone) if gone.kind() == ErrorKind::Conflict => Ok(color.to_owned()),
        kept => kept,
    }
}

pub fn keep(calendars: &mut [CalendarView]) -> Result<()> {
    let chosen = chosen()?;
    for found in calendars.iter_mut().filter(|found| found.leavable) {
        if let Some(color) = chosen.get(&found.id) {
            found.color.clone_from(color);
        }
    }
    let is_new = |found: &CalendarView| found.leavable && !chosen.contains_key(&found.id);
    let mut taken: Vec<&str> = calendars
        .iter()
        .filter(|found| !is_new(found))
        .map(|found| nearest(&found.color))
        .collect();
    for found in calendars.iter_mut().filter(|found| is_new(found)) {
        let wanted = nearest(&found.color);
        let is_free = |color: &&str| !taken.contains(color);
        let color = Some(wanted)
            .filter(is_free)
            .or_else(|| COLORS.into_iter().find(is_free))
            .unwrap_or(wanted);
        found.color = first_seen(&found.id, color)?;
        taken.push(nearest(&found.color));
    }
    Ok(())
}
