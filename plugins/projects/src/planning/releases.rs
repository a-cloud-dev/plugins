use std::collections::HashMap;

use acloud::prelude::*;

use crate::access::{self, Level};
use crate::names::Names;
use crate::project::config;
use crate::tables::Approver;
use crate::web_links::{self, WebLinkView};

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct EpicProgress {
    pub epic_id: i64,
    pub total: i64,
    pub done: i64,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ReleaseView {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub start_date: Option<String>,
    pub release_date: Option<String>,
    pub description: String,
    pub released: bool,
    pub archived: bool,
    pub total: i64,
    pub done: i64,
    pub driver_id: Option<String>,
    pub driver: Option<String>,
    pub approvers: Vec<ApproverView>,
    pub links: Vec<WebLinkView>,
}

#[acloud::data]
pub struct ApproverView {
    pub id: String,
    pub name: Option<String>,
    pub state: String,
    pub at: Option<i64>,
}

pub fn epic_progress(projects: &[i64]) -> Result<Vec<EpicProgress>> {
    let rows: Vec<(i64, i64, i64)> = acloud::db::statement(concat!(
        r#"SELECT i."parent_id", count(*), count(i."resolved_at") FROM "issue" i
           WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
             AND i."parent_id" = ANY(ARRAY(SELECT e."id" FROM "issue" e WHERE e."type_id" = ANY(ARRAY(SELECT t."id" FROM "issue_type" t WHERE t."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND t."level" = 0))"#,
        seen!("e", "$2"),
        r#")) AND i."archived_at" IS NULL"#,
        seen!("i", "$2"),
        r#"
           GROUP BY i."parent_id" ORDER BY i."parent_id""#
    ))
    .bind(acloud::http::Json(projects.to_vec()))
    .bind(access::sight()?)
    .rows()?;
    Ok(rows
        .into_iter()
        .map(|(epic_id, total, done)| EpicProgress {
            epic_id,
            total,
            done,
        })
        .collect())
}

pub fn list(projects: &[i64]) -> Result<Vec<ReleaseView>> {
    for project in projects {
        access::require(*project, Level::Viewer)?;
    }
    let counted: Vec<(i64, i64, i64)> = acloud::db::statement(concat!(
        r#"SELECT v."version_id", count(*), count(i."resolved_at") FROM "issue_version" v
           JOIN "issue" i ON i."id" = v."issue_id"
           WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND i."archived_at" IS NULL"#,
        seen!("i", "$2"),
        r#" GROUP BY v."version_id""#
    ))
    .bind(acloud::http::Json(projects.to_vec()))
    .bind(access::sight()?)
    .rows()?;
    let counts: HashMap<i64, (i64, i64)> = counted
        .into_iter()
        .map(|(id, total, done)| (id, (total, done)))
        .collect();
    let versions = config::versions(projects)?;
    let names = Names::load(versions.iter().flat_map(|v| {
        let approvers = v.approvers.iter().flat_map(|held| &held.0);
        let approvers = approvers.map(|entry| entry.person.clone());
        approvers.chain(v.driver_id.clone())
    }))?;
    let ids: Vec<i64> = versions.iter().map(|v| v.id.get()).collect();
    let mut links = web_links::of_versions(&ids)?;
    let approver = |entry: Approver| ApproverView {
        name: names.get(&entry.person),
        id: entry.person,
        state: entry.state,
        at: entry.at,
    };
    Ok(versions
        .into_iter()
        .map(|v| {
            let (total, done) = counts.get(&v.id.get()).copied().unwrap_or_default();
            ReleaseView {
                links: links.remove(&v.id.get()).unwrap_or_default(),
                id: v.id.get(),
                project_id: v.project_id,
                name: v.name,
                start_date: v.start_date,
                release_date: v.release_date,
                description: v.description,
                released: v.released,
                archived: v.archived,
                total,
                done,
                driver: v.driver_id.as_deref().and_then(|id| names.get(id)),
                driver_id: v.driver_id,
                approvers: v
                    .approvers
                    .map(|held| held.0)
                    .unwrap_or_default()
                    .into_iter()
                    .map(approver)
                    .collect(),
            }
        })
        .collect())
}
