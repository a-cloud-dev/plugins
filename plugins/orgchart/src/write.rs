use std::collections::{HashMap, HashSet};

use acloud::prelude::*;
use acloud::{db, live};

use crate::language::refuse;
use crate::profile::{self, Position};
use crate::state::{self, Look, Looks};
use crate::tables::{Change, Chart, Holder, NewChange, NewHolder, NewSeat, Seat};
use crate::{find, tree};

pub const MOST_SEATS: usize = 10_000;
const AT_ONCE: usize = 500;
const LOCK: &str = r#"SELECT "id" FROM "chart" WHERE "id" = $1 FOR UPDATE"#;
const TAKEN: &str = r#"SELECT "name" FROM "holder" WHERE "chart" = $1
    AND "person" IN (SELECT jsonb_array_elements_text($2))
    AND "seat" NOT IN (SELECT jsonb_array_elements_text($3)::bigint) LIMIT 1"#;
const LEAVE: &str = r#"DELETE FROM "holder" WHERE "chart" = $1
    AND "seat" IN (SELECT jsonb_array_elements_text($2)::bigint)"#;
const UPDATE: &str = r#"UPDATE "seat" SET "title" = n."title", "department" = n."department",
    "place" = n."place", "lead" = n."lead", "second" = n."second", "deputy" = n."deputy",
    "gone" = n."gone"
    FROM (SELECT ("one"->>'id')::bigint AS "id", "one"->>'title' AS "title",
      "one"->>'department' AS "department", "one"->>'place' AS "place",
      ("one"->>'lead')::bigint AS "lead", ("one"->>'second')::bigint AS "second",
      ("one"->>'deputy')::bigint AS "deputy", ("one"->>'gone')::boolean AS "gone"
      FROM jsonb_array_elements($2) AS "one") AS n
    WHERE "seat"."id" = n."id" AND "seat"."chart" = $1"#;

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

#[data]
struct Line {
    id: i64,
    title: String,
    department: String,
    place: String,
    lead: Option<i64>,
    second: Option<i64>,
    deputy: Option<i64>,
    gone: bool,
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
    let known: Vec<i64> = wanted.iter().map(|one| one.seat).collect();
    let held: Vec<i64> = known.iter().copied().filter(|seat| *seat > 0).collect();
    let before = state::some(chart.id, &held)?;
    if held.iter().any(|seat| !before.contains_key(seat)) {
        return Err(Error::not_found());
    }
    let mut changes: Vec<Wanted> = wanted
        .into_iter()
        .filter(|one| before.get(&one.seat) != Some(&one.look))
        .collect();
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    check(chart, &changes)?;
    let made = insert(chart, &mut changes)?;
    let after: Looks = changes
        .into_iter()
        .map(|one| (one.seat, one.look))
        .collect();
    store(chart, &after)?;
    note(chart, deed, &before, &after)?;
    find::changed(chart, &after)?;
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
            "A chart holds at most 10,000 positions",
            "Ein Organigramm fasst höchstens 10.000 Positionen",
        ));
    }
    if leads
        .values()
        .flatten()
        .any(|lead| !leads.contains_key(lead))
    {
        return Err(refuse(
            "The lead of this position is no longer in the chart",
            "Die Leitung dieser Position steht nicht mehr im Organigramm",
        ));
    }
    let moved = changes.iter().map(|one| one.seat);
    if !tree::in_circles(&leads, moved).is_empty() {
        return Err(refuse(
            "Nobody can lead themselves, not even through others",
            "Niemand kann sich selbst leiten, auch nicht über andere",
        ));
    }
    once_each(chart, changes)
}

fn once_each(chart: &Chart, changes: &[Wanted]) -> Result<()> {
    let twice = |name: &str| {
        Error::invalid(format!(
            "{name} {}",
            crate::language::say(
                "already has a position in this chart",
                "hat schon eine Position in diesem Organigramm"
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

fn insert(chart: &Chart, changes: &mut [Wanted]) -> Result<Vec<i64>> {
    let fresh: Vec<usize> = (0..changes.len())
        .filter(|at| changes[*at].seat <= 0)
        .collect();
    let rows = fresh.iter().map(|_| NewSeat {
        chart: chart.id,
        lead: None,
        second: None,
        deputy: None,
        title: String::new(),
        department: String::new(),
        place: String::new(),
        gone: false,
    });
    let made: Vec<i64> = Seat::insert_all(rows)?
        .iter()
        .map(|seat| seat.id.get())
        .collect();
    let ids: HashMap<i64, i64> = fresh
        .iter()
        .zip(&made)
        .map(|(at, id)| (changes[*at].seat, *id))
        .collect();
    let settle = |id: i64| ids.get(&id).copied().unwrap_or(id);
    for one in changes {
        one.seat = settle(one.seat);
        one.look.lead = one.look.lead.map(settle);
        one.look.second = one.look.second.map(settle);
        one.look.deputy = one.look.deputy.map(settle);
    }
    Ok(made)
}

fn store(chart: &Chart, after: &Looks) -> Result<()> {
    let seats: Vec<i64> = after.keys().copied().collect();
    for part in seats.chunks(AT_ONCE) {
        db::statement(LEAVE)
            .bind(chart.id)
            .bind(Json(part.to_vec()))
            .execute()?;
        let lines = part.iter().filter_map(|id| Some((id, after.get(id)?)));
        let lines: Vec<Line> = lines.map(|(id, look)| line(*id, look)).collect();
        db::statement(UPDATE)
            .bind(chart.id)
            .bind(Json(lines))
            .execute()?;
    }
    Holder::insert_all(
        after
            .iter()
            .flat_map(|(seat, look)| sitting(chart, *seat, look)),
    )?;
    profile::set(positions(after))
}

fn line(id: i64, look: &Look) -> Line {
    Line {
        id,
        title: look.title.clone(),
        department: look.department.clone(),
        place: look.place.clone(),
        lead: look.lead,
        second: look.second,
        deputy: look.deputy,
        gone: look.gone,
    }
}

fn sitting(chart: &Chart, seat: i64, look: &Look) -> Vec<NewHolder> {
    let all = look.holders.iter().zip(0..);
    all.map(|(one, rank)| NewHolder {
        chart: chart.id,
        seat: Id::from(seat),
        person: one.person.clone(),
        rank,
        name: one.name.clone(),
        address: one.address.clone(),
        phone: one.phone.clone(),
        place: one.place.clone(),
        since: one.since.clone(),
    })
    .collect()
}

fn positions(after: &Looks) -> Vec<Position> {
    let all = after.values().flat_map(|look| {
        let people = look.holders.iter().filter_map(|one| one.person.clone());
        people.map(|person| Position {
            person,
            title: look.title.clone(),
            department: look.department.clone(),
        })
    });
    all.collect()
}

fn note(chart: &Chart, deed: &Deed, before: &Looks, after: &Looks) -> Result<()> {
    let at = Timestamp::now();
    let rows = after.iter().map(|(seat, look)| NewChange {
        chart: chart.id,
        seat: Id::from(*seat),
        step: deed.step.clone(),
        action: deed.action.to_owned(),
        by: deed.by.clone(),
        by_name: deed.by_name.clone(),
        at,
        before: before.get(seat).cloned().map(Json),
        after: Json(look.clone()),
        undone: false,
    });
    Change::insert_all(rows).map(drop)
}
