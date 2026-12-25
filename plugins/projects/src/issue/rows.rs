use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::more::More;
use crate::access;
use crate::names::Names;

const AT_ONCE: usize = 400;

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct IssueRow {
    pub id: i64,
    pub key: String,
    pub project_id: i64,
    pub project_key: String,
    pub number: i64,
    pub summary: String,
    pub type_id: i64,
    pub status_id: i64,
    pub priority: i32,
    pub assignee_id: Option<String>,
    #[serde(default)]
    pub assignee_name: Option<String>,
    pub reporter_id: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub points: Option<f64>,
    pub parent_id: Option<i64>,
    pub parent_key: Option<String>,
    pub parent_summary: Option<String>,
    pub sprint_id: Option<i64>,
    pub rank: String,
    pub labels: Vec<String>,
    pub resolved: bool,
    pub flagged: bool,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub security_id: Option<i64>,
    pub team_id: Option<i64>,
    pub team_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub more: Option<More>,
}

const SELECT: &str = concat!(
    r#"SELECT jsonb_build_object(
    'id', i."id", 'key', concat(p."key", '-', i."number"), 'projectId', i."project_id",
    'projectKey', p."key", 'number', i."number", 'summary', i."summary",
    'typeId', i."type_id", 'statusId', i."status_id", 'priority', i."priority",
    'assigneeId', i."assignee_id", 'reporterId', i."reporter_id",
    'startDate', i."start_date", 'dueDate', i."due_date", 'points', i."points",
    'parentId', i."parent_id",
    'parentKey', CASE WHEN par."id" IS NULL THEN NULL ELSE concat(p."key", '-', par."number") END,
    'parentSummary', par."summary", 'sprintId', i."sprint_id", 'rank', i."rank",
    'labels', i."labels", 'resolved', i."resolved_at" IS NOT NULL, 'flagged', i."flagged_at" IS NOT NULL,
    'archived', i."archived_at" IS NOT NULL,
    'createdAt', i."created_at", 'updatedAt', i."updated_at", 'securityId', i."security_id",
    'teamId', i."team_id", 'teamName', (SELECT m."name" FROM "team" m WHERE m."id" = i."team_id"))
  FROM "issue" i JOIN "project" p ON p."id" = i."project_id"
  LEFT JOIN "issue" par ON par."id" = i."parent_id""#,
    seen!("par", "$2"),
    r#" WHERE i."id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$2")
);

pub fn load(ids: &[i64]) -> Result<Vec<IssueRow>> {
    let sight = Json(access::sight()?.0);
    let mut found = HashMap::new();
    for chunk in ids.chunks(AT_ONCE) {
        let rows: Vec<(Json<IssueRow>,)> = acloud::db::statement(SELECT)
            .bind(Json(json!(chunk)))
            .bind(sight.clone())
            .rows()?;
        for (Json(row),) in rows {
            found.insert(row.id, row);
        }
    }
    let names = Names::load(found.values().filter_map(|r| r.assignee_id.clone()))?;
    Ok(ids
        .iter()
        .filter_map(|id| found.remove(id))
        .map(|mut row| {
            row.assignee_name = names.of(row.assignee_id.as_deref());
            row
        })
        .collect())
}

pub fn one(id: i64) -> Result<IssueRow> {
    load(&[id])?.pop().ok_or_else(crate::fail::not_found)
}
