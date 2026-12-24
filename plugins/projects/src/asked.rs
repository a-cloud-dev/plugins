use acloud::prelude::*;

use crate::access::{self, Visible};

const SHOWN: i64 = 10;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    pub id: i64,
    pub name: String,
    pub project_key: String,
    pub project: String,
    pub release_date: Option<String>,
    pub total: i64,
    pub done: i64,
}

type Row = (i64, String, String, String, Option<String>, i64, i64);

const UNDECIDED: &str = concat!(
    r#"SELECT v."id", v."name", p."key", p."name", v."release_date", count(i."id"), count(i."resolved_at")
    FROM "fix_version" v JOIN "project" p ON p."id" = v."project_id"
    LEFT JOIN "issue_version" h ON h."version_id" = v."id"
    LEFT JOIN "issue" i ON i."id" = h."issue_id" AND i."archived_at" IS NULL"#,
    seen!("i", "$1"),
    r#" WHERE NOT v."released" AND NOT v."archived" AND p."archived_at" IS NULL
      AND v."approvers" @> jsonb_build_array(jsonb_build_object('person', cast($2 AS text), 'state', 'open'))
      AND v."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))
    GROUP BY v."id", v."name", p."key", p."name", v."release_date"
    ORDER BY v."release_date" NULLS LAST, v."id" LIMIT $3"#
);

pub fn list(visible: &Visible) -> Result<Vec<Asked>> {
    let rows: Vec<Row> = acloud::db::statement(UNDECIDED)
        .bind(visible.sight())
        .bind(access::person())
        .bind(SHOWN)
        .rows()?;
    let one = |(id, name, project_key, project, release_date, total, done): Row| Asked {
        id,
        name,
        project_key,
        project,
        release_date,
        total,
        done,
    };
    Ok(rows.into_iter().map(one).collect())
}
