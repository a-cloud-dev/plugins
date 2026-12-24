use acloud::prelude::*;

use super::ids;
use super::releases::{self, ReleaseView};
use crate::access;
use crate::issue::rows::{self, IssueRow};

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ReleaseHub {
    pub release: ReleaseView,
    pub issues: Vec<IssueRow>,
    pub slipped: Vec<IssueRow>,
    pub open_pulls: i64,
    pub failed_builds: i64,
}

const HELD: &str = concat!(
    r#"SELECT i."id" FROM "issue_version" v JOIN "issue" i ON i."id" = v."issue_id"
    WHERE v."version_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" ORDER BY i."resolved_at" IS NOT NULL, i."priority" DESC, i."number" LIMIT 500"#
);

const SLIPPED: &str = concat!(
    r#"SELECT i."id" FROM "issue" i
    WHERE i."project_id" = $4 AND i."archived_at" IS NULL
      AND NOT EXISTS (SELECT 1 FROM "issue_version" v WHERE v."issue_id" = i."id" AND v."version_id" = $1)
      AND EXISTS (SELECT 1 FROM "activity" a WHERE a."issue_id" = i."id" AND a."field" = 'fixVersions'
        AND position(concat(', ', cast($3 AS text), ', ') IN concat(', ', a."old_value", ', ')) > 0)"#,
    seen!("i", "$2"),
    r#" ORDER BY i."number" LIMIT 100"#
);

const WARNED: &str = concat!(
    r#"SELECT count(DISTINCT i."id") FILTER (WHERE c."kind" = 'pull' AND c."state" IN ('open', 'draft')),
      count(DISTINCT i."id") FILTER (WHERE c."kind" = 'build' AND c."state" = 'failed')
    FROM "issue_version" v JOIN "issue" i ON i."id" = v."issue_id" JOIN "code_item" c ON c."issue_id" = i."id"
    WHERE v."version_id" = $1 AND i."archived_at" IS NULL AND i."resolved_at" IS NOT NULL"#,
    seen!("i", "$2")
);

pub fn show(project: i64, id: i64) -> Result<ReleaseHub> {
    let release = releases::list(&[project])?
        .into_iter()
        .find(|release| release.id == id)
        .ok_or_else(crate::fail::not_found)?;
    let sight = access::sight()?;
    let held = ids(acloud::db::statement(HELD).bind(id).bind(sight.clone()))?;
    let slipped = acloud::db::statement(SLIPPED)
        .bind(id)
        .bind(sight.clone())
        .bind(release.name.clone())
        .bind(project);
    let warned: Vec<(i64, i64)> = acloud::db::statement(WARNED).bind(id).bind(sight).rows()?;
    let (open_pulls, failed_builds) = warned.first().copied().unwrap_or_default();
    Ok(ReleaseHub {
        issues: rows::load(&held)?,
        slipped: rows::load(&ids(slipped)?)?,
        release,
        open_pulls,
        failed_builds,
    })
}
