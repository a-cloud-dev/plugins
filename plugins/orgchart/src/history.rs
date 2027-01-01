use std::collections::{BTreeMap, HashMap, HashSet};

use acloud::db;
use acloud::prelude::*;

use crate::access::{Part, Reach};
use crate::card::veiled;
use crate::edit;
use crate::language::refuse;
use crate::state::{self, Look, Looks};
use crate::write::{self, Deed, Wanted};

const STEPS_SHOWN: i64 = 50;
const LINES_SHOWN: i64 = 5;
const LONGEST: usize = 300;
const MOST_BYTES: usize = 300_000;
const STEPS: &str = r#"SELECT "step", max("id"), min("action"), min("by_name"), max("at"),
    count(*), bool_and("undone") FROM "change" WHERE "chart" = $1
    AND ($4::jsonb IS NULL OR "seat" IN (SELECT jsonb_array_elements_text($4)::bigint))
    GROUP BY "step" HAVING max("id") < $2 ORDER BY max("id") DESC LIMIT $3"#;
const LINES: &str = r#"SELECT "step", "seat", "before", "after" FROM
    (SELECT *, sum(300 + coalesce(octet_length("before"::text), 0) + octet_length("after"::text))
       OVER (ORDER BY "newest" DESC, "id") AS "size"
     FROM (SELECT "step", "seat", "before", "after", "id",
         row_number() OVER (PARTITION BY "step" ORDER BY "id") AS "rank",
         max("id") OVER (PARTITION BY "step") AS "newest"
       FROM "change" WHERE "chart" = $1
         AND "step" IN (SELECT jsonb_array_elements_text($2))
         AND ($4::jsonb IS NULL OR "seat" IN (SELECT jsonb_array_elements_text($4)::bigint)))
       AS "first" WHERE "rank" <= $3) AS "sized"
    WHERE "size" <= 400000 ORDER BY "newest" DESC, "id""#;
const OF_STEP: &str = r#"SELECT "seat", "before", "after" FROM
    (SELECT *, sum(100 + coalesce(octet_length("before"::text), 0) + octet_length("after"::text))
       OVER (ORDER BY "seat") AS "size"
     FROM (SELECT "seat", "before", "after" FROM "change"
       WHERE "chart" = $1 AND "step" = $2 AND "undone" = false AND "seat" > $3
       ORDER BY "seat" LIMIT 300) AS "next") AS "sized"
    WHERE "size" <= 400000 ORDER BY "seat""#;
const UNDONE: &str = r#"UPDATE "change" SET "undone" = true WHERE "chart" = $1 AND "step" = $2"#;

type StepRow = (String, Id, String, String, Timestamp, i64, bool);
type LineRow = (String, Id, Option<Json<Look>>, Json<Look>);

#[data]
pub struct Difference {
    pub field: String,
    pub before: String,
    pub after: String,
}

#[data]
pub struct ChangeLine {
    pub seat: i64,
    pub label: String,
    pub kind: String,
    pub differences: Vec<Difference>,
}

#[data]
pub struct Step {
    pub step: String,
    pub last: i64,
    pub action: String,
    pub by: String,
    pub at: Timestamp,
    pub count: i64,
    pub undone: bool,
    pub lines: Vec<ChangeLine>,
}

#[data]
pub struct Steps {
    pub steps: Vec<Step>,
    pub next: Option<i64>,
}

fn people(look: &Look, field: impl Fn(&crate::state::Sitting) -> &str) -> String {
    let words = look.holders.iter().map(field);
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    words.join(", ")
}

pub fn differences(before: &Look, after: &Look, others: &Looks) -> Vec<Difference> {
    let name = |id: Option<i64>| {
        let found = id.and_then(|id| others.get(&id));
        found.map(Look::label).unwrap_or_default()
    };
    let all = [
        (
            "people",
            people(before, |one| &one.name),
            people(after, |one| &one.name),
        ),
        ("title", before.title.clone(), after.title.clone()),
        (
            "department",
            before.department.clone(),
            after.department.clone(),
        ),
        ("lead", name(before.lead), name(after.lead)),
        ("second", name(before.second), name(after.second)),
        ("deputy", name(before.deputy), name(after.deputy)),
        ("roles", before.roles.join(", "), after.roles.join(", ")),
        ("place", place(before), place(after)),
        (
            "address",
            people(before, |one| &one.address),
            people(after, |one| &one.address),
        ),
        (
            "phone",
            people(before, |one| &one.phone),
            people(after, |one| &one.phone),
        ),
        (
            "since",
            people(before, |one| &one.since),
            people(after, |one| &one.since),
        ),
    ];
    let changed = all.into_iter().filter(|(_, before, after)| before != after);
    changed
        .map(|(field, before, after)| Difference {
            field: field.to_owned(),
            before: brief(before),
            after: brief(after),
        })
        .collect()
}

pub struct Room(usize);

impl Default for Room {
    fn default() -> Self {
        Self(MOST_BYTES)
    }
}

impl Room {
    pub fn take(&mut self, differences: Vec<Difference>) -> Vec<Difference> {
        let each = differences
            .iter()
            .map(|one| one.before.len() + one.after.len());
        let size = 2 * each.sum::<usize>() + 60 * differences.len();
        if size > self.0 {
            return Vec::new();
        }
        self.0 -= size;
        differences
    }
}

pub fn brief(text: String) -> String {
    if text.chars().count() <= LONGEST {
        return text;
    }
    let start: String = text.chars().take(LONGEST).collect();
    format!("{start}…")
}

fn place(look: &Look) -> String {
    if look.holders.is_empty() {
        return look.place.clone();
    }
    people(look, |one| &one.place)
}

fn kind(before: Option<&Look>, after: &Look) -> &'static str {
    match before {
        None => "added",
        Some(before) if before.gone && !after.gone => "added",
        Some(before) if after.gone && !before.gone => "removed",
        _ => "changed",
    }
}

pub fn links<'a>(looks: impl Iterator<Item = &'a Look>) -> Vec<i64> {
    let all = looks.flat_map(|look| [look.lead, look.second, look.deputy]);
    let ids: HashSet<i64> = all.flatten().collect();
    ids.into_iter().collect()
}

fn line(reach: &Reach, row: LineRow, others: &Looks) -> (String, ChangeLine) {
    let (step, seat, before, after) = row;
    let seat = seat.get();
    let before = before.map(|look| veiled(reach, seat, look.0));
    let after = veiled(reach, seat, after.0);
    let kind = kind(before.as_ref(), &after);
    let named = match (&before, kind) {
        (Some(before), "removed") => before.label(),
        _ => after.label(),
    };
    let before = before.unwrap_or_default();
    let shown = ChangeLine {
        seat,
        label: named,
        kind: kind.to_owned(),
        differences: if kind == "changed" {
            differences(&before, &after, others)
        } else {
            Vec::new()
        },
    };
    (step, shown)
}

fn part(reach: &Reach) -> Result<Option<Json<Vec<i64>>>> {
    match &reach.part {
        Part::All => Ok(None),
        Part::Below { seats, .. } => Ok(Some(Json(seats.iter().copied().collect()))),
        Part::Nothing => Err(Error::not_found()),
    }
}

fn whole_steps(rows: &[StepRow], lines: &[LineRow]) -> usize {
    let mut held: HashMap<&str, i64> = HashMap::new();
    for line in lines {
        *held.entry(line.0.as_str()).or_default() += 1;
    }
    let is_whole = |row: &&StepRow| held.get(row.0.as_str()) == Some(&row.5.min(LINES_SHOWN));
    rows.iter().take_while(is_whole).count().max(1)
}

pub fn read(reach: &Reach, before: Option<i64>) -> Result<Steps> {
    let part = part(reach)?;
    let mut rows: Vec<StepRow> = db::statement(STEPS)
        .bind(reach.chart.id)
        .bind(before.unwrap_or(i64::MAX))
        .bind(STEPS_SHOWN)
        .bind(part.clone())
        .rows()?;
    let steps: Vec<String> = rows.iter().map(|row| row.0.clone()).collect();
    let found: Vec<LineRow> = db::statement(LINES)
        .bind(reach.chart.id)
        .bind(Json(steps))
        .bind(LINES_SHOWN)
        .bind(part)
        .rows()?;
    let is_more = rows.len() as i64 == STEPS_SHOWN;
    let fit = whole_steps(&rows, &found);
    let is_cut = fit < rows.len();
    rows.truncate(fit);
    let last = rows.last().filter(|_| is_more || is_cut);
    let next = last.map(|row| row.1.get());
    let looks = found
        .iter()
        .flat_map(|row| row.2.iter().map(|look| &look.0).chain([&row.3.0]));
    let others = state::some(reach.chart.id, &links(looks))?;
    let mut lines: BTreeMap<String, Vec<ChangeLine>> = BTreeMap::new();
    let mut room = Room::default();
    for row in found {
        let (step, mut shown) = line(reach, row, &others);
        shown.differences = room.take(shown.differences);
        shown.label = brief(shown.label);
        lines.entry(step).or_default().push(shown);
    }
    let steps = rows.into_iter().map(|row| {
        let (step, last, action, by, at, count, undone) = row;
        Step {
            lines: lines.remove(&step).unwrap_or_default(),
            step,
            last: last.get(),
            action,
            by,
            at,
            count,
            undone,
        }
    });
    Ok(Steps {
        steps: steps.collect(),
        next,
    })
}

type UndoRow = (Id, Option<Json<Look>>, Json<Look>);

fn rows_of(chart: Id, step: &str) -> Result<Vec<UndoRow>> {
    let mut rows: Vec<UndoRow> = Vec::new();
    loop {
        let after = rows.last().map_or(Id::from(0), |row| row.0);
        let part: Vec<UndoRow> = db::statement(OF_STEP)
            .bind(chart)
            .bind(step.to_owned())
            .bind(after)
            .rows()?;
        if part.is_empty() {
            return Ok(rows);
        }
        rows.extend(part);
    }
}

pub fn undo(reach: &Reach, step: &str) -> Result<Deed> {
    let rows = rows_of(reach.chart.id, step)?;
    if rows.is_empty() {
        return Err(Error::not_found());
    }
    let ids: Vec<i64> = rows.iter().map(|row| row.0.get()).collect();
    let now = state::some(reach.chart.id, &ids)?;
    let mut wanted = Vec::with_capacity(rows.len());
    for (seat, before, after) in rows {
        let seat = seat.get();
        if now.get(&seat) != Some(&after.0) {
            return Err(refuse(
                "This was changed again since, so it cannot be undone",
                "Das wurde seitdem noch einmal geändert und lässt sich nicht zurücknehmen",
            ));
        }
        let look = before.map_or_else(
            || Look {
                gone: true,
                holders: Vec::new(),
                ..after.0.clone()
            },
            |look| look.0,
        );
        if !reach.may_edit() {
            edit::check(reach, Some(seat), &after, &look)?;
        }
        wanted.push(Wanted { seat, look });
    }
    let deed = Deed::mine("undone")?;
    write::put(&reach.chart, &deed, now, wanted)?;
    db::statement(UNDONE)
        .bind(reach.chart.id)
        .bind(step.to_owned())
        .execute()?;
    Ok(deed)
}
