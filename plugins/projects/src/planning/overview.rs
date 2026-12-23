use acloud::prelude::*;

use super::releases::{self, EpicProgress};
use crate::access::{self, Level};
use crate::dates::{self, DAY};
use crate::issue::detail::ActivityView;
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
}

#[acloud::data]
pub struct Counts {
    pub completed: i64,
    pub updated: i64,
    pub created: i64,
    pub due: i64,
}

#[acloud::data]
pub struct Happened {
    pub key: String,
    pub summary: String,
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
    pub counts: Counts,
    pub cells: Vec<Cell>,
    pub epics: Vec<EpicLine>,
    pub changes: Vec<Happened>,
}

const COUNTS: &str = concat!(
    r#"SELECT count(*) FILTER (WHERE i."resolved_at" >= $3),
      count(*) FILTER (WHERE i."updated_at" >= $3),
      count(*) FILTER (WHERE i."created_at" >= $3),
      count(*) FILTER (WHERE i."resolved_at" IS NULL AND i."due_date" >= $4 AND i."due_date" <= $5)
    FROM "issue" i WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2")
);

const CELLS: &str = concat!(
    r#"SELECT i."status_id", i."type_id", i."priority", coalesce(i."assignee_id", ''), count(*)
    FROM "issue" i WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" GROUP BY i."status_id", i."type_id", i."priority", coalesce(i."assignee_id", '')"#
);

const EPICS: &str = concat!(
    r#"SELECT i."id", concat(p."key", '-', i."number"), i."summary"
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id" JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL AND i."resolved_at" IS NULL AND t."level" = 0"#,
    seen!("i", "$2"),
    r#" ORDER BY i."rank", i."id" LIMIT 8"#
);

const CHANGES: &str = concat!(
    r#"SELECT a."id", concat(p."key", '-', i."number"), i."summary"
    FROM "activity" a JOIN "issue" i ON i."id" = a."issue_id" JOIN "project" p ON p."id" = i."project_id"
    WHERE a."issue_id" IN (SELECT i."id" FROM "issue" i
        WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" ORDER BY i."updated_at" DESC, i."id" DESC LIMIT 20)
    ORDER BY a."id" DESC LIMIT $3"#
);

fn counts(project: i64) -> Result<Counts> {
    let now = dates::now();
    let found: Option<(i64, i64, i64, i64)> = acloud::db::statement(COUNTS)
        .bind(project)
        .bind(access::sight()?)
        .bind(now - LATELY * DAY)
        .bind(dates::date_text(now))
        .bind(dates::date_text(now + LATELY * DAY))
        .one()?;
    let (completed, updated, created, due) = found.unwrap_or_default();
    Ok(Counts {
        completed,
        updated,
        created,
        due,
    })
}

fn cells(project: i64) -> Result<Vec<Cell>> {
    let found: Vec<(i64, i64, i32, String, i64)> = acloud::db::statement(CELLS)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    let people = found.iter().map(|cell| cell.3.clone());
    let names = Names::load(people.filter(|person| !person.is_empty()))?;
    let one = |(status, kind, priority, person, count): (i64, i64, i32, String, i64)| Cell {
        status,
        kind,
        priority,
        name: names.get(&person),
        person,
        count,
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

fn changes(project: i64) -> Result<Vec<Happened>> {
    let found: Vec<(i64, String, String)> = acloud::db::statement(CHANGES)
        .bind(project)
        .bind(access::sight()?)
        .bind(MOST_CHANGES as i64)
        .rows()?;
    let ids: Vec<i64> = found.iter().map(|(id, ..)| *id).collect();
    let held = Activity::query().filter(Activity::ID.is_in(ids)).all()?;
    let held = secrecy::without_hidden_links(held)?;
    let names = Names::load(held.iter().map(|change| change.actor_id.clone()))?;
    let one = |(id, key, summary): (i64, String, String)| {
        let change = held.iter().find(|change| change.id.get() == id)?;
        Some(Happened {
            key,
            summary,
            change: ActivityView::of(change, &names),
        })
    };
    Ok(found.into_iter().filter_map(one).collect())
}

pub fn of(project: i64) -> Result<Overview> {
    access::require(project, Level::Viewer)?;
    Ok(Overview {
        counts: counts(project)?,
        cells: cells(project)?,
        epics: epics(project)?,
        changes: changes(project)?,
    })
}
