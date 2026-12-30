use std::collections::{BTreeMap, HashSet};

use acloud::db;
use acloud::prelude::*;

use crate::access::Reach;
use crate::card::veiled;
use crate::language::refuse;
use crate::state::{self, Look, Looks};
use crate::write::{self, Deed, Wanted};

const STEPS_SHOWN: i64 = 50;
const LINES_SHOWN: i64 = 5;
const STEPS: &str = r#"SELECT "step", max("id"), min("action"), min("by_name"), max("at"),
    count(*), bool_and("undone") FROM "change" WHERE "chart" = $1
    GROUP BY "step" HAVING max("id") < $2 ORDER BY max("id") DESC LIMIT $3"#;
const LINES: &str = r#"SELECT "step", "seat", "before", "after" FROM
    (SELECT "step", "seat", "before", "after", "id",
       row_number() OVER (PARTITION BY "step" ORDER BY "id") AS "rank"
     FROM "change" WHERE "chart" = $1
       AND "step" IN (SELECT jsonb_array_elements_text($2))) AS "first"
    WHERE "rank" <= $3 ORDER BY "id""#;
const OF_STEP: &str = r#"SELECT "seat", "before", "after" FROM "change"
    WHERE "chart" = $1 AND "step" = $2 AND "undone" = false AND "seat" > $3
    ORDER BY "seat" LIMIT 300"#;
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
            before,
            after,
        })
        .collect()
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

fn links<'a>(looks: impl Iterator<Item = &'a Look>) -> Vec<i64> {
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

pub fn read(reach: &Reach, before: Option<i64>) -> Result<Steps> {
    if !reach.may_edit() {
        return Err(Error::not_found());
    }
    let rows: Vec<StepRow> = db::statement(STEPS)
        .bind(reach.chart.id)
        .bind(before.unwrap_or(i64::MAX))
        .bind(STEPS_SHOWN)
        .rows()?;
    let next = rows
        .last()
        .filter(|_| rows.len() as i64 == STEPS_SHOWN)
        .map(|row| row.1.get());
    let steps: Vec<&String> = rows.iter().map(|row| &row.0).collect();
    let found: Vec<LineRow> = db::statement(LINES)
        .bind(reach.chart.id)
        .bind(Json(steps.into_iter().cloned().collect::<Vec<String>>()))
        .bind(LINES_SHOWN)
        .rows()?;
    let looks = found
        .iter()
        .flat_map(|row| row.2.iter().map(|look| &look.0).chain([&row.3.0]));
    let others = state::some(reach.chart.id, &links(looks))?;
    let mut lines: BTreeMap<String, Vec<ChangeLine>> = BTreeMap::new();
    for row in found {
        let (step, shown) = line(reach, row, &others);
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

fn may_undo(reach: &Reach, seat: i64, before: Option<&Look>, after: &Look) -> Result<()> {
    if !after.gone {
        reach.require_change(seat)?;
    }
    before.map_or(Ok(()), |look| reach.require_lead(look.lead))
}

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
    write::lock(reach.chart.id)?;
    let rows = rows_of(reach.chart.id, step)?;
    if rows.is_empty() {
        return Err(Error::not_found());
    }
    for (seat, before, after) in &rows {
        may_undo(
            reach,
            seat.get(),
            before.as_ref().map(|look| &look.0),
            after,
        )?;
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
                ..after.0
            },
            |look| look.0,
        );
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
