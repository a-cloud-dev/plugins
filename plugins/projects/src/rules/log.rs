use acloud::prelude::*;

use crate::access::{self, Level};

const RUNS_SHOWN: i64 = 100;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct RunView {
    pub id: i64,
    pub rule_id: i64,
    pub key: String,
    pub at: i64,
    pub outcome: String,
    pub detail: String,
    pub gone: bool,
}

const RUNS: &str = concat!(
    r#"SELECT l."id", l."rule_id",
    CASE WHEN i."id" IS NULL THEN l."gone" ELSE concat(p."key", '-', i."number") END, l."at",
    l."outcome", l."detail", i."id" IS NULL
  FROM "rule_log" l LEFT JOIN "issue" i ON i."id" = l."issue_id" LEFT JOIN "project" p ON p."id" = i."project_id"
  WHERE (l."project_id" = $1 OR i."project_id" = $1)
    AND (i."id" IS NULL OR (i."project_id" = ANY(cast(replace(replace(cast($3 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$3"),
    r#")) ORDER BY l."at" DESC, l."id" DESC LIMIT $2"#
);

pub fn runs(project: i64) -> Result<Vec<RunView>> {
    access::require(project, Level::Admin)?;
    let found: Vec<(i64, i64, String, i64, String, String, bool)> = acloud::db::statement(RUNS)
        .bind(project)
        .bind(RUNS_SHOWN)
        .bind(access::sight()?)
        .rows()?;
    Ok(found
        .into_iter()
        .map(|(id, rule_id, key, at, outcome, detail, gone)| RunView {
            id,
            rule_id,
            key,
            at,
            outcome,
            detail,
            gone,
        })
        .collect())
}
