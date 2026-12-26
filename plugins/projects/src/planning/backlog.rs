use acloud::prelude::*;

use super::advice::{self, Usual};
use super::ids;
use super::sprints::SprintView;
use crate::access::{self, Level};
use crate::issue::rows::{self, IssueRow};
use crate::project::config;

const PORTION: i64 = 100;
const MOST: i64 = 1500;

#[acloud::data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct BacklogAsked {
    pub text: String,
    pub mine: bool,
    pub epic: String,
    pub version: i64,
    pub shown: i64,
}

#[acloud::data]
pub struct EpicName {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub total: i64,
    pub done: i64,
}

#[acloud::data]
pub struct Backlog {
    pub issues: Vec<IssueRow>,
    pub epics: Vec<EpicName>,
    pub sprints: Vec<SprintView>,
    pub asked: BacklogAsked,
    pub total: i64,
    pub points: f64,
    pub usual: Option<Usual>,
}

const IN_SPRINTS: &str = concat!(
    r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    JOIN "sprint" s ON s."id" = i."sprint_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$3"),
    r#" AND t."level" = 1 AND s."project_id" = $1 AND s."state" <> 'closed'
      AND (i."resolved_at" IS NULL OR s."state" = 'active')
      AND ($2 = 0 OR EXISTS (SELECT 1 FROM "issue_version" h WHERE h."issue_id" = i."id" AND h."version_id" = $2))
    ORDER BY i."rank", i."id" LIMIT 1000"#
);

const EPICS: &str = concat!(
    r#"WITH "high" AS MATERIALIZED (SELECT i."id", i."project_id", i."number", i."summary", i."rank" FROM "issue" i
      WHERE i."type_id" = ANY(ARRAY(SELECT t."id" FROM "issue_type" t WHERE t."project_id" = $1 AND t."level" = 0))
        AND i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" ORDER BY i."rank", i."id" LIMIT 500)
    SELECT h."id", concat(p."key", '-', h."number"), h."summary", coalesce(c."total", 0), coalesce(c."done", 0)
    FROM "high" h JOIN "project" p ON p."id" = h."project_id"
    LEFT JOIN (SELECT k."parent_id", count(*) AS "total", count(k."resolved_at") AS "done" FROM "issue" k
      WHERE k."parent_id" = ANY(ARRAY(SELECT "id" FROM "high")) AND k."project_id" = $1 AND k."archived_at" IS NULL"#,
    seen!("k", "$2"),
    r#" GROUP BY k."parent_id") c ON c."parent_id" = h."id"
    ORDER BY h."rank", h."id""#
);

const WAITING: &str = concat!(
    r#"SELECT i."id", count(*) OVER (),
      cast(COALESCE(sum(i."points") OVER (), 0) AS double precision)
    FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    JOIN "project" p ON p."id" = i."project_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$7"),
    r#" AND t."level" = 1 AND i."resolved_at" IS NULL
      AND i."sprint_id" IS NULL
      AND ($2 = '' OR i."summary" ILIKE $2 OR lower(concat(p."key", '-', i."number")) LIKE $2)
      AND ($3 = '' OR i."assignee_id" = $3)
      AND ($4 = 0 OR ($4 = -1 AND i."parent_id" IS NULL) OR i."parent_id" = $4)
      AND ($6 = 0 OR EXISTS (SELECT 1 FROM "issue_version" h WHERE h."issue_id" = i."id" AND h."version_id" = $6))
    ORDER BY i."rank", i."id" LIMIT $5"#
);

fn pattern(text: &str) -> String {
    let words = text.trim().to_lowercase();
    if words.is_empty() {
        return words;
    }
    let plain = words
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{plain}%")
}

fn waiting(project: i64, asked: &BacklogAsked) -> Result<Vec<(i64, i64, f64)>> {
    let epic = match asked.epic.as_str() {
        "none" => -1,
        epic => epic.parse().unwrap_or(0),
    };
    let person = match asked.mine {
        true => access::person(),
        false => String::new(),
    };
    acloud::db::statement(WAITING)
        .bind(project)
        .bind(pattern(&asked.text))
        .bind(person)
        .bind(epic)
        .bind(asked.shown)
        .bind(asked.version)
        .bind(access::sight()?)
        .rows()
}

pub fn backlog(project: i64, asked: BacklogAsked) -> Result<Backlog> {
    access::require(project, Level::Viewer)?;
    let mut shown = ids(acloud::db::statement(IN_SPRINTS)
        .bind(project)
        .bind(asked.version)
        .bind(access::sight()?))?;
    let epics: Vec<(i64, String, String, i64, i64)> = acloud::db::statement(EPICS)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    let room = MOST - i64::try_from(shown.len()).unwrap_or(MOST);
    let asked = BacklogAsked {
        shown: asked.shown.clamp(PORTION, room.max(PORTION)),
        ..asked
    };
    let waiting = waiting(project, &asked)?;
    let (total, points) = waiting.first().map_or((0, 0.0), |row| (row.1, row.2));
    shown.extend(waiting.iter().map(|row| row.0));
    Ok(Backlog {
        issues: rows::load(&shown)?,
        epics: epics
            .into_iter()
            .map(|(id, key, summary, total, done)| EpicName {
                id,
                key,
                summary,
                total,
                done,
            })
            .collect(),
        sprints: config::view(project)?.sprints,
        asked,
        total,
        points,
        usual: advice::usual(project)?,
    })
}
