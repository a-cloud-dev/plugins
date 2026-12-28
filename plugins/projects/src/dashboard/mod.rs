pub mod change;
mod measured;

use std::collections::HashMap;

use acloud::prelude::*;
use acloud::sharing;

use crate::access::{self, Visible};
use crate::dates::DAY;
use crate::fail;
use crate::issue::rows::{self, IssueRow};
use crate::names::Names;
use crate::planning::burndown::{self, BurndownPoint};
use crate::planning::overview::Happened;
use crate::planning::reports::ThroughputPoint;
use crate::search::run;
use crate::tables::{Dashboard, Gadget};
use crate::zone;

const LIST_ROWS: usize = 10;
const BUCKETS: usize = 12;
const COLUMNS: usize = 6;
const WEEKS: i64 = 8;

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct GadgetView {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub query: String,
    pub group_by: Option<String>,
    pub across: Option<String>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct DashboardView {
    pub id: i64,
    pub name: String,
    pub mine: bool,
    pub owner_name: String,
}

#[acloud::data]
pub struct Bucket {
    pub label: String,
    pub count: i64,
}

#[acloud::data]
pub struct Line {
    pub label: String,
    pub total: i64,
    pub counts: Vec<i64>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Running {
    pub id: i64,
    pub name: String,
    pub project: String,
    pub ends_at: Option<i64>,
    pub issues: i64,
    pub done: i64,
    pub points: f64,
    pub points_done: f64,
}

#[acloud::data]
#[derive(Default)]
pub struct Found {
    pub total: i64,
    pub issues: Vec<IssueRow>,
    pub buckets: Vec<Bucket>,
    pub columns: Vec<String>,
    pub lines: Vec<Line>,
    pub weeks: Vec<ThroughputPoint>,
    pub sprints: Vec<Running>,
    pub burndown: Vec<BurndownPoint>,
    pub days: Vec<measured::Days>,
    pub stays: Vec<measured::Stayed>,
    pub ahead: Vec<measured::Ahead>,
    pub changes: Vec<Happened>,
}

#[acloud::data]
pub struct GadgetData {
    pub gadget: GadgetView,
    #[serde(flatten)]
    pub found: Found,
    pub error: Option<String>,
}

fn view(g: Gadget) -> GadgetView {
    GadgetView {
        id: g.id.get(),
        title: g.title,
        kind: g.kind,
        query: g.query,
        group_by: g.group_by,
        across: g.across,
    }
}

fn named(group: &str, words: impl Iterator<Item = String>) -> Result<Names> {
    match group {
        "assignee" => Names::load(words),
        _ => Names::load([]),
    }
}

fn label(names: &Names, word: &str) -> String {
    names.get(word).unwrap_or_else(|| word.to_owned())
}

fn buckets(query: &str, group: &str, visible: &Visible) -> Result<Found> {
    let (counted, total) = run::grouped(query, group, visible)?;
    let names = named(group, counted.iter().map(|(word, _)| word.clone()))?;
    Ok(Found {
        total,
        buckets: counted
            .into_iter()
            .take(BUCKETS)
            .map(|(word, count)| Bucket {
                label: label(&names, &word),
                count,
            })
            .collect(),
        ..Found::default()
    })
}

fn largest(
    cells: &[(String, String, i64)],
    at: fn(&(String, String, i64)) -> &String,
) -> Vec<String> {
    let mut sums: HashMap<&String, i64> = HashMap::new();
    for cell in cells {
        *sums.entry(at(cell)).or_default() += cell.2;
    }
    let mut words: Vec<(&String, i64)> = sums.into_iter().collect();
    words.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    words.into_iter().map(|(word, _)| word.clone()).collect()
}

fn matrix(query: &str, (group, across): (&str, &str), visible: &Visible) -> Result<Found> {
    let cells = run::crossed(query, (group, across), visible)?;
    let mut lines = largest(&cells, |cell| &cell.0);
    let mut columns = largest(&cells, |cell| &cell.1);
    lines.truncate(BUCKETS);
    columns.truncate(COLUMNS);
    let counts: HashMap<(&str, &str), i64> = cells
        .iter()
        .map(|(line, column, count)| ((line.as_str(), column.as_str()), *count))
        .collect();
    let names = (
        named(group, lines.iter().cloned())?,
        named(across, columns.iter().cloned())?,
    );
    let lines = lines.iter().map(|line| Line {
        label: label(&names.0, line),
        total: cells.iter().filter(|c| c.0 == *line).map(|c| c.2).sum(),
        counts: columns
            .iter()
            .map(|column| *counts.get(&(line, column)).unwrap_or(&0))
            .collect(),
    });
    Ok(Found {
        total: cells.iter().map(|cell| cell.2).sum(),
        lines: lines.collect(),
        columns: columns.iter().map(|word| label(&names.1, word)).collect(),
        ..Found::default()
    })
}

fn first_day() -> i64 {
    zone::here().day() - WEEKS * 7 + 1
}

fn trend(query: &str, visible: &Visible) -> Result<Found> {
    let first = first_day();
    let found = run::flowing(query, zone::here().midnight(first), visible)?;
    let weeks = (0..WEEKS).map(|week| {
        let (created, resolved) = found
            .iter()
            .find(|(at, _, _)| *at == week)
            .map_or((0, 0), |(_, created, resolved)| (*created, *resolved));
        ThroughputPoint {
            at: (first + week * 7) * DAY,
            created,
            resolved,
        }
    });
    Ok(Found {
        total: found.iter().map(|(_, created, _)| created).sum(),
        weeks: weeks.collect(),
        ..Found::default()
    })
}

fn running(query: &str, visible: &Visible) -> Result<Found> {
    let found = run::sprinting(query, visible)?;
    let sprints = found.into_iter().map(
        |(id, name, project, ends_at, issues, done, points, points_done)| Running {
            id,
            name,
            project,
            ends_at,
            issues,
            done,
            points,
            points_done,
        },
    );
    let sprints: Vec<Running> = sprints.collect();
    Ok(Found {
        total: sprints.iter().map(|sprint| sprint.issues).sum(),
        sprints,
        ..Found::default()
    })
}

fn burning(query: &str, visible: &Visible) -> Result<Found> {
    let mut found = running(query, visible)?;
    found.sprints.retain(|sprint| sprint.points > 0.0);
    found.sprints.truncate(1);
    if let Some(sprint) = found.sprints.first() {
        found.total = sprint.issues;
        found.burndown = burndown::of(sprint.id)?;
    }
    Ok(found)
}

fn evaluate(gadget: &GadgetView, visible: &Visible) -> Result<Found> {
    let query = gadget.query.as_str();
    match (gadget.kind.as_str(), &gadget.group_by, &gadget.across) {
        ("count" | "ring", Some(group), _) => buckets(query, group, visible),
        ("matrix", Some(group), Some(across)) => matrix(query, (group, across), visible),
        ("trend", _, _) => trend(query, visible),
        ("sprint", _, _) => running(query, visible),
        ("burndown", _, _) => burning(query, visible),
        ("age", _, _) => measured::ages(query, visible),
        ("resolution", _, _) => measured::solved(query, visible),
        ("stays", _, _) => measured::stays(query, visible),
        ("releases", _, _) => measured::releases(query, visible),
        ("activity", _, _) => measured::activity(query, visible),
        ("note", _, _) => Ok(Found::default()),
        _ => {
            let wanted = run::Wanted {
                query,
                offset: 0,
                limit: LIST_ROWS,
            };
            let (ids, total) = run::ids(&wanted, visible)?;
            Ok(Found {
                total,
                issues: rows::load(&ids)?,
                ..Found::default()
            })
        }
    }
}

fn filled(gadget: GadgetView, visible: &Visible) -> Result<GadgetData> {
    let (found, error) = match evaluate(&gadget, visible) {
        Ok(found) => (found, None),
        Err(error) if error.kind().status() < 500 => {
            (Found::default(), Some(error.message().to_owned()))
        }
        Err(error) => return Err(error),
    };
    Ok(GadgetData {
        gadget,
        found,
        error,
    })
}

fn own() -> Result<Vec<Dashboard>> {
    Dashboard::query()
        .filter(Dashboard::OWNER_ID.eq(access::person()))
        .order_by("id")
        .all()
}

pub fn all() -> Result<Vec<DashboardView>> {
    let mut found = own()?;
    let given = sharing::accessible("dashboard", "view")?;
    let ids = given.iter().filter_map(|held| held.id.parse().ok());
    let foreign: Vec<Id> = ids
        .filter(|id: &i64| found.iter().all(|own| own.id.get() != *id))
        .map(Id::from)
        .collect();
    if !foreign.is_empty() {
        let more = Dashboard::query().filter(Dashboard::ID.is_in(foreign));
        found.extend(more.order_by("id").all()?);
    }
    let person = access::person();
    let others = found.iter().filter(|held| held.owner_id != person);
    let names = Names::load(others.map(|held| held.owner_id.clone()))?;
    Ok(found
        .into_iter()
        .map(|held| DashboardView {
            id: held.id.get(),
            mine: held.owner_id == person,
            owner_name: names.get(&held.owner_id).unwrap_or_default(),
            name: held.name,
        })
        .collect())
}

pub fn chosen(all: &[DashboardView], wanted: Option<i64>) -> Result<Option<i64>> {
    match wanted {
        Some(id) if all.iter().any(|held| held.id == id) => Ok(wanted),
        Some(_) => Err(fail::not_found()),
        None => Ok(all.iter().find(|held| held.mine).map(|held| held.id)),
    }
}

pub fn gadgets(dashboard: Option<i64>) -> Result<Vec<GadgetData>> {
    let query = match dashboard {
        Some(id) => Gadget::query().filter(Gadget::DASHBOARD_ID.eq(Some(id))),
        None => Gadget::query()
            .filter(Gadget::USER_ID.eq(access::person()))
            .filter(Gadget::DASHBOARD_ID.is_null()),
    };
    let found = query.order_by("position").order_by("id").all()?;
    let visible = Visible::load()?;
    found
        .into_iter()
        .map(|gadget| filled(view(gadget), &visible))
        .collect()
}
