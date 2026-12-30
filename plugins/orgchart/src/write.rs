use std::collections::HashSet;

use acloud::prelude::*;
use acloud::{db, live};

use crate::language::refuse;
use crate::state::{self, Look, Looks};
use crate::tables::Chart;
use crate::{find, keep, tree};

pub const MOST_SEATS: usize = 6_000;
const MOST_PEOPLE: i64 = 8_000;
const MOST_TEXT: i64 = 7_000_000;
const MOST_IN_STEP: usize = 5_500_000;
const OTHERS: &str = r#"SELECT
    (SELECT count(*) FROM "holder" WHERE "chart" = $1
      AND "seat" NOT IN (SELECT jsonb_array_elements_text($2)::bigint)),
    (SELECT coalesce(sum(octet_length("name") + octet_length("address")
        + octet_length("phone") + octet_length("place")), 0)::bigint
      FROM "holder" WHERE "chart" = $1
      AND "seat" NOT IN (SELECT jsonb_array_elements_text($2)::bigint)),
    (SELECT coalesce(sum(octet_length("title") + octet_length("department")
        + octet_length("place") + octet_length("roles"::text)), 0)::bigint
      FROM "seat" WHERE "chart" = $1 AND "gone" = false
      AND "id" NOT IN (SELECT jsonb_array_elements_text($2)::bigint))"#;
const LOCK: &str = r#"SELECT "id" FROM "chart" WHERE "id" = $1 FOR UPDATE"#;
const TAKEN: &str = r#"SELECT "name" FROM "holder" WHERE "chart" = $1
    AND "person" IN (SELECT jsonb_array_elements_text($2))
    AND "seat" NOT IN (SELECT jsonb_array_elements_text($3)::bigint) LIMIT 1"#;

pub struct Deed {
    pub step: String,
    pub action: &'static str,
    pub by: String,
    pub by_name: String,
}

pub struct Wanted {
    pub seat: i64,
    pub look: Look,
}

impl Deed {
    pub fn of(action: &'static str, by: String, by_name: String) -> Self {
        Self {
            step: Uuid::random().to_string(),
            action,
            by,
            by_name,
        }
    }

    pub fn mine(action: &'static str) -> Result<Self> {
        let actor = me()?;
        Ok(Self::of(action, actor.id, actor.name))
    }
}

pub fn lock(chart: Id) -> Result<()> {
    let found: Option<(Id,)> = db::statement(LOCK).bind(chart).one()?;
    found.map(drop).ok_or_else(Error::not_found)
}

pub fn apply(chart: &Chart, deed: &Deed, wanted: Vec<Wanted>) -> Result<Vec<i64>> {
    lock(chart.id)?;
    let held = wanted.iter().map(|one| one.seat);
    let held: Vec<i64> = held.filter(|seat| *seat > 0).collect();
    let before = state::some(chart.id, &held)?;
    put(chart, deed, before, wanted)
}

pub fn put(chart: &Chart, deed: &Deed, before: Looks, wanted: Vec<Wanted>) -> Result<Vec<i64>> {
    let mut held = wanted.iter().map(|one| one.seat).filter(|seat| *seat > 0);
    if held.any(|seat| !before.contains_key(&seat)) {
        return Err(Error::not_found());
    }
    let mut changes: Vec<Wanted> = wanted
        .into_iter()
        .filter(|one| before.get(&one.seat) != Some(&one.look))
        .collect();
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let held = changes.iter().filter_map(|one| before.get(&one.seat));
    let looks = held.chain(changes.iter().map(|one| &one.look));
    if looks.map(Look::size).sum::<usize>() > MOST_IN_STEP {
        return Err(too_much());
    }
    check(chart, &changes)?;
    let made = keep::fresh(chart.id, &mut changes)?;
    find::changed(chart, &changes)?;
    keep::store(chart.id, deed, before, changes)?;
    live::changed(chart)?;
    Ok(made)
}

pub fn check(chart: &Chart, changes: &[Wanted]) -> Result<()> {
    let mut leads = tree::leads(chart.id)?;
    for one in changes {
        match one.look.gone {
            true => leads.remove(&one.seat),
            false => leads.insert(one.seat, one.look.lead),
        };
    }
    if leads.len() > MOST_SEATS {
        return Err(refuse(
            "A chart holds at most 6,000 positions",
            "Ein Organigramm fasst höchstens 6.000 Stellen",
        ));
    }
    if leads
        .values()
        .flatten()
        .any(|lead| !leads.contains_key(lead))
    {
        return Err(refuse(
            "The lead of this position is no longer in the chart",
            "Die Leitung dieser Stelle steht nicht mehr im Organigramm",
        ));
    }
    let moved = changes.iter().map(|one| one.seat);
    if !tree::in_circles(&leads, moved).is_empty() {
        return Err(refuse(
            "Nobody can lead themselves, not even through others",
            "Niemand kann sich selbst leiten, auch nicht über andere",
        ));
    }
    crowd(chart, changes)?;
    once_each(chart, changes)
}

fn crowd(chart: &Chart, changes: &[Wanted]) -> Result<()> {
    let seats: Vec<i64> = changes.iter().map(|one| one.seat).collect();
    let others: Option<(i64, i64, i64)> = db::statement(OTHERS)
        .bind(chart.id)
        .bind(Json(seats))
        .one()?;
    let (people, of_people, of_seats) = others.unwrap_or_default();
    let here: usize = changes.iter().map(|one| one.look.holders.len()).sum();
    if people + i64::try_from(here)? > MOST_PEOPLE {
        return Err(refuse(
            "A chart holds at most 8,000 people",
            "Ein Organigramm fasst höchstens 8.000 Personen",
        ));
    }
    let here: usize = changes.iter().map(|one| one.look.size()).sum();
    if of_people + of_seats + i64::try_from(here)? > MOST_TEXT {
        return Err(refuse(
            "The chart is full: all titles, departments and roles together are too long",
            "Das Organigramm ist voll: Titel, Abteilungen und Rollen sind zusammen zu lang",
        ));
    }
    Ok(())
}

pub fn too_much() -> Error {
    refuse(
        "This is too much text at once. Bring the list in parts, half of the rows each",
        "Das ist zu viel Text auf einmal. Übernimm die Liste in Teilen, je die Hälfte der Zeilen",
    )
}

fn once_each(chart: &Chart, changes: &[Wanted]) -> Result<()> {
    let twice = |name: &str| {
        Error::invalid(format!(
            "{name} {}",
            crate::language::say(
                "already has a position in this chart",
                "hat schon eine Stelle in diesem Organigramm"
            )
        ))
    };
    let mut seen: HashSet<&str> = HashSet::new();
    for one in changes.iter().flat_map(|one| &one.look.holders) {
        if let Some(person) = &one.person
            && !seen.insert(person)
        {
            return Err(twice(&one.name));
        }
    }
    let people: Vec<String> = seen.into_iter().map(str::to_owned).collect();
    let seats: Vec<i64> = changes.iter().map(|one| one.seat).collect();
    let taken: Option<(String,)> = db::statement(TAKEN)
        .bind(chart.id)
        .bind(Json(people))
        .bind(Json(seats))
        .one()?;
    taken.map_or(Ok(()), |(name,)| Err(twice(&name)))
}
