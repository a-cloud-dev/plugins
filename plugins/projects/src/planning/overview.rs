use acloud::prelude::*;

use super::releases::{self, EpicProgress};
use crate::access::{self, Level};
use crate::dates::{self, DAY};
use crate::issue::detail::ActivityView;
use crate::issue::picks;
use crate::names::Names;
use crate::secrecy;
use crate::tables::Activity;

const LATELY: i64 = 7;
const MOST_CHANGES: usize = 30;

#[acloud::data]
pub struct Cell {
    pub status: i64,
    pub kind: i64,
    pub priority: i32,
    pub person: String,
    pub name: Option<String>,
    pub count: i64,
    pub completed: i64,
    pub updated: i64,
    pub created: i64,
    pub due: i64,
}

#[acloud::data]
pub struct ComponentLine {
    pub name: String,
    pub lead: Option<String>,
    pub open: i64,
    pub total: i64,
}

#[acloud::data]
pub struct Happened {
    pub key: String,
    pub summary: String,
    pub kind: i64,
    pub priority: i32,
    pub person: String,
    pub change: ActivityView,
}

#[acloud::data]
pub struct EpicLine {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub progress: EpicProgress,
}

#[acloud::data]
pub struct Overview {
    pub cells: Vec<Cell>,
    pub epics: Vec<EpicLine>,
    pub components: Vec<ComponentLine>,
    pub changes: Vec<Happened>,
    pub labels: Vec<String>,
}

const CELLS: &str = concat!(
    r#"SELECT i."status_id", i."type_id", i."priority", coalesce(i."assignee_id", ''), count(*),
      count(*) FILTER (WHERE i."resolved_at" >= $3),
      count(*) FILTER (WHERE i."updated_at" >= $3),
      count(*) FILTER (WHERE i."created_at" >= $3),
      count(*) FILTER (WHERE i."resolved_at" IS NULL AND i."due_date" >= $4 AND i."due_date" <= $5)
    FROM "issue" i WHERE i."project_id" = $1 AND i."archived_at" IS NULL
      AND ($6 = '[]' OR i."labels" ?| ARRAY(SELECT jsonb_array_elements_text($6)))"#,
    seen!("i", "$2"),
    r#" GROUP BY i."status_id", i."type_id", i."priority", coalesce(i."assignee_id", '')"#
);

const EPICS: &str = concat!(
    r#"SELECT i."id", concat(p."key", '-', i."number"), i."summary"
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id"
    WHERE i."type_id" = ANY(ARRAY(SELECT t."id" FROM "issue_type" t WHERE t."project_id" = $1 AND t."level" = 0))
      AND i."project_id" = $1 AND i."archived_at" IS NULL AND i."resolved_at" IS NULL"#,
    seen!("i", "$2"),
    r#" ORDER BY i."rank", i."id" LIMIT 8"#
);

const COMPONENTS: &str = concat!(
    r#"SELECT c."name", coalesce(c."lead_id", ''), count(i."id") FILTER (WHERE i."resolved_at" IS NULL), count(i."id")
    FROM "component" c LEFT JOIN "issue_component" h ON h."component_id" = c."id"
    LEFT JOIN "issue" i ON i."id" = h."issue_id" AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" WHERE c."project_id" = $1 GROUP BY c."id", c."name", c."lead_id"
    ORDER BY 3 DESC, 1 LIMIT 50"#
);

const CHANGES: &str = concat!(
    r#"SELECT a."id", concat(p."key", '-', i."number"), i."summary",
      i."type_id", i."priority", coalesce(i."assignee_id", '')
    FROM "activity" a JOIN "issue" i ON i."id" = a."issue_id" JOIN "project" p ON p."id" = i."project_id"
    WHERE a."issue_id" IN (SELECT i."id" FROM "issue" i
        WHERE i."project_id" = $1 AND i."archived_at" IS NULL
          AND ($4 = '[]' OR i."labels" ?| ARRAY(SELECT jsonb_array_elements_text($4)))"#,
    seen!("i", "$2"),
    r#" ORDER BY i."updated_at" DESC, i."id" DESC LIMIT 20)
    ORDER BY a."at" DESC, a."id" DESC LIMIT $3"#
);

const CHANGES_OF: &str = r#"SELECT a."id", concat(p."key", '-', i."number"), i."summary",
      i."type_id", i."priority", coalesce(i."assignee_id", '')
    FROM "activity" a JOIN "issue" i ON i."id" = a."issue_id" JOIN "project" p ON p."id" = i."project_id"
    WHERE a."issue_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    ORDER BY a."at" DESC, a."id" DESC LIMIT $2"#;

type CellRow = (i64, i64, i32, String, i64, i64, i64, i64, i64);

fn cells(project: i64, labels: &[String]) -> Result<Vec<Cell>> {
    let (now, today) = (dates::now(), crate::zone::clock());
    let found: Vec<CellRow> = acloud::db::statement(CELLS)
        .bind(project)
        .bind(access::sight()?)
        .bind(now - LATELY * DAY)
        .bind(dates::date_text(today))
        .bind(dates::date_text(today + LATELY * DAY))
        .bind(Json(labels.to_vec()))
        .rows()?;
    let people = found.iter().map(|cell| cell.3.clone());
    let names = Names::load(people.filter(|person| !person.is_empty()))?;
    let one = |row: CellRow| {
        let (status, kind, priority, person, count, completed, updated, created, due) = row;
        Cell {
            status,
            kind,
            priority,
            name: names.get(&person),
            person,
            count,
            completed,
            updated,
            created,
            due,
        }
    };
    Ok(found.into_iter().map(one).collect())
}

fn components(project: i64) -> Result<Vec<ComponentLine>> {
    let found: Vec<(String, String, i64, i64)> = acloud::db::statement(COMPONENTS)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    let leads = found.iter().map(|(_, lead, ..)| lead.clone());
    let names = Names::load(leads.filter(|lead| !lead.is_empty()))?;
    let one = |(name, lead, open, total): (String, String, i64, i64)| ComponentLine {
        name,
        lead: names.get(&lead),
        open,
        total,
    };
    Ok(found.into_iter().map(one).collect())
}

fn epics(project: i64) -> Result<Vec<EpicLine>> {
    let found: Vec<(i64, String, String)> = acloud::db::statement(EPICS)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let mut held = releases::epic_progress(&[project])?;
    let one = |(id, key, summary): (i64, String, String)| {
        let at = held.iter().position(|progress| progress.epic_id == id);
        Some(EpicLine {
            id,
            key,
            summary,
            progress: held.swap_remove(at?),
        })
    };
    Ok(found.into_iter().filter_map(one).collect())
}

type ChangeRow = (i64, String, String, i64, i32, String);

fn changes(project: i64, labels: &[String]) -> Result<Vec<Happened>> {
    let found: Vec<ChangeRow> = acloud::db::statement(CHANGES)
        .bind(project)
        .bind(access::sight()?)
        .bind(MOST_CHANGES as i64)
        .bind(Json(labels.to_vec()))
        .rows()?;
    happened(found)
}

pub fn changes_of(issues: Vec<i64>) -> Result<Vec<Happened>> {
    let found = acloud::db::statement(CHANGES_OF)
        .bind(Json(issues))
        .bind(MOST_CHANGES as i64)
        .rows()?;
    happened(found)
}

fn happened(found: Vec<ChangeRow>) -> Result<Vec<Happened>> {
    let ids: Vec<i64> = found.iter().map(|(id, ..)| *id).collect();
    let held = Activity::query().filter(Activity::ID.is_in(ids)).all()?;
    let held = secrecy::without_hidden_links(held)?;
    let names = Names::load(held.iter().map(|change| change.actor_id.clone()))?;
    let one = |(id, key, summary, kind, priority, person): ChangeRow| {
        let change = held.iter().find(|change| change.id.get() == id)?;
        Some(Happened {
            key,
            summary,
            kind,
            priority,
            person,
            change: ActivityView::of(change, &names),
        })
    };
    Ok(found.into_iter().filter_map(one).collect())
}

pub fn of(project: i64, labels: &[String]) -> Result<Overview> {
    access::require(project, Level::Viewer)?;
    Ok(Overview {
        cells: cells(project, labels)?,
        epics: epics(project)?,
        components: components(project)?,
        changes: changes(project, labels)?,
        labels: picks::labels(project)?,
    })
}
