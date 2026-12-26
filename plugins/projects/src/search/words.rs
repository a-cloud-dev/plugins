use acloud::prelude::*;

use crate::access::Visible;
use crate::names::Names;
use crate::project::directory;

const MOST: usize = 200;

#[acloud::data]
#[derive(Default)]
pub struct Known {
    pub project: Vec<String>,
    pub status: Vec<String>,
    pub kind: Vec<String>,
    pub sprint: Vec<String>,
    pub labels: Vec<String>,
    pub people: Vec<String>,
    pub team: Vec<String>,
}

#[acloud::data]
#[derive(Default)]
pub struct KnownOpen {
    #[serde(default)]
    pub project: String,
}

const NAMES: &str = concat!(
    r#"WITH p AS (SELECT "id", "key" FROM "project"
      WHERE "id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[])) AND ($2 = 0 OR "id" = $2)),
    i AS (SELECT i."labels", i."assignee_id" FROM "issue" i
      WHERE i."project_id" IN (SELECT p."id" FROM p) AND i."archived_at" IS NULL"#,
    seen!("i", "$1"),
    r#")
    SELECT 'project', p."key", cast(0 AS bigint) FROM p
    UNION ALL SELECT 'status', s."name", count(*) FROM "status" s JOIN p ON p."id" = s."project_id" GROUP BY s."name"
    UNION ALL SELECT 'type', t."name", count(*) FROM "issue_type" t JOIN p ON p."id" = t."project_id" GROUP BY t."name"
    UNION ALL SELECT 'sprint', n."name", max(n."id") FROM "sprint" n JOIN p ON p."id" = n."project_id" GROUP BY n."name"
    UNION ALL SELECT 'team', m."name", cast(0 AS bigint) FROM "team" m
    UNION ALL SELECT 'person', i."assignee_id", count(*) FROM i WHERE i."assignee_id" IS NOT NULL GROUP BY i."assignee_id"
    UNION ALL SELECT 'label', l."label", count(*)
      FROM (SELECT jsonb_array_elements_text(i."labels") AS "label" FROM i) l GROUP BY l."label"
    ORDER BY 3 DESC, 2"#
);

pub fn known(open: &KnownOpen) -> Result<Known> {
    let project = match open.project.as_str() {
        "" => 0,
        key => directory::resolve(key)?,
    };
    let found: Vec<(String, String, i64)> = acloud::db::statement(NAMES)
        .bind(Visible::load()?.sight())
        .bind(project)
        .rows()?;
    let mut held = Known::default();
    let mut people = Vec::new();
    for (kind, name, _) in found {
        let list = match kind.as_str() {
            "project" => &mut held.project,
            "status" => &mut held.status,
            "type" => &mut held.kind,
            "sprint" => &mut held.sprint,
            "team" => &mut held.team,
            "label" => &mut held.labels,
            _ => &mut people,
        };
        if list.len() < MOST {
            list.push(name);
        }
    }
    let names = Names::load(people.iter().cloned())?;
    held.people = people.iter().filter_map(|id| names.get(id)).collect();
    Ok(held)
}
