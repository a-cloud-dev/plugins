use acloud::prelude::*;

use super::load;
use crate::access::{self, Level};

#[acloud::data]
pub struct ParentChoice {
    pub id: i64,
    pub key: String,
    pub summary: String,
}

#[acloud::data]
pub struct Picks {
    pub labels: Vec<String>,
    pub parents: Vec<ParentChoice>,
}

const LABELS: &str = concat!(
    r#"SELECT f."label" FROM (
      SELECT jsonb_array_elements_text("labels") AS "label" FROM "issue" i WHERE "project_id" = $1"#,
    seen!("i", "$2"),
    r#") f
    GROUP BY f."label" ORDER BY count(*) DESC, f."label" LIMIT 400"#
);

const PARENTS: &str = concat!(
    r#"SELECT i."id", concat(p."key", '-', i."number"), i."summary"
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id" JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$3"),
    r#" AND i."id" <> $2
      AND t."level" = (SELECT o."level" - 1 FROM "issue" s JOIN "issue_type" o ON o."id" = s."type_id" WHERE s."id" = $2)
    ORDER BY i."resolved_at" IS NOT NULL, i."updated_at" DESC, i."id" LIMIT 450"#
);

pub fn of(id: i64) -> Result<Picks> {
    let project = load(id, Level::Viewer)?.project.id.get();
    let labels: Vec<(String,)> = acloud::db::statement(LABELS)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    let parents: Vec<(i64, String, String)> = acloud::db::statement(PARENTS)
        .bind(project)
        .bind(id)
        .bind(access::sight()?)
        .rows()?;
    Ok(Picks {
        labels: labels.into_iter().map(|(label,)| label).collect(),
        parents: parents
            .into_iter()
            .map(|(id, key, summary)| ParentChoice { id, key, summary })
            .collect(),
    })
}
