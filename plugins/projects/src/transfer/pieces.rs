use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::access::Visible;

const BYTES: i64 = 250_000;
const MOST: usize = 150;
const ISSUES_AT_ONCE: usize = 2_000;
const ROWS_AT_ONCE: usize = 4_000;

macro_rules! listed {
    ($at:literal) => {
        concat!(
            "ANY(cast(replace(replace(cast($",
            $at,
            " AS text), '[', '{'), ']', '}') AS bigint[]))"
        )
    };
}

const SIZES: &str = concat!(
    r#"SELECT i."id", cast(octet_length(coalesce(cast(i."description" AS text), '')) + 1000 AS bigint)
  FROM "issue" i WHERE i."id" = "#,
    listed!("1"),
    r#" AND i."id" > $2 ORDER BY i."id" LIMIT 4000"#
);

const COMMENT_SIZES: &str = concat!(
    r#"SELECT c."id", cast(octet_length(cast(c."body" AS text)) + 200 AS bigint)
  FROM "comment" c WHERE c."audience" IS NULL AND c."issue_id" = "#,
    listed!("1"),
    r#" AND c."id" > $2 ORDER BY c."id" LIMIT 4000"#
);

const WORK_SIZES: &str = concat!(
    r#"SELECT w."id", cast(octet_length(w."note") + 200 AS bigint) FROM "worklog" w
  WHERE w."issue_id" = "#,
    listed!("1"),
    r#" AND w."id" > $2 ORDER BY w."id" LIMIT 4000"#
);

const CORE: &str = concat!(
    r#"SELECT jsonb_build_object('id', i."id", 'description', i."description",
  'resolution', i."resolution", 'resolved', i."resolved_at",
  'original', i."original_estimate", 'remaining', i."remaining_estimate",
  'sprint', (SELECT s."name" FROM "sprint" s WHERE s."id" = i."sprint_id"),
  'components', (SELECT coalesce(jsonb_agg(c."name" ORDER BY c."name"), '[]'::jsonb)
    FROM "issue_component" h JOIN "component" c ON c."id" = h."component_id" WHERE h."issue_id" = i."id"),
  'versions', (SELECT coalesce(jsonb_agg(v."name" ORDER BY v."name"), '[]'::jsonb)
    FROM "issue_version" h JOIN "fix_version" v ON v."id" = h."version_id" WHERE h."issue_id" = i."id"),
  'affected', (SELECT coalesce(jsonb_agg(v."name" ORDER BY v."name"), '[]'::jsonb)
    FROM "issue_affected" h JOIN "fix_version" v ON v."id" = h."version_id" WHERE h."issue_id" = i."id"),
  'own', (SELECT coalesce(jsonb_agg(jsonb_build_array(f."name", f."kind", h."value") ORDER BY f."id"), '[]'::jsonb)
    FROM "issue_value" h JOIN "custom_field" f ON f."id" = h."field_id" WHERE h."issue_id" = i."id"),
  'links', (SELECT coalesce(jsonb_agg(jsonb_build_array(l."kind", concat(p."key", '-', o."number")) ORDER BY l."id"), '[]'::jsonb)
    FROM "issue_link" l JOIN "issue" o ON o."id" = l."to_id" JOIN "project" p ON p."id" = o."project_id"
    WHERE l."from_id" = i."id"
      AND o."project_id" = ANY(cast(replace(replace(cast($2 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("o", "$2"),
    r#"))
  FROM "issue" i WHERE i."id" = "#,
    listed!("1")
);

const COMMENTS: &str = concat!(
    r#"SELECT c."issue_id", c."author_id", c."created_at", c."body" FROM "comment" c WHERE c."id" = "#,
    listed!("1"),
    r#" ORDER BY c."id""#
);

const WORK: &str = concat!(
    r#"SELECT w."issue_id", w."user_id", w."worked_on", w."minutes", w."note" FROM "worklog" w WHERE w."id" = "#,
    listed!("1"),
    r#" ORDER BY w."id""#
);

#[acloud::data]
pub struct Core {
    pub id: i64,
    pub description: Option<Value>,
    pub resolution: Option<String>,
    pub resolved: Option<i64>,
    pub original: Option<i32>,
    pub remaining: Option<i32>,
    pub sprint: Option<String>,
    pub components: Vec<String>,
    pub versions: Vec<String>,
    pub affected: Vec<String>,
    pub own: Vec<(String, String, Value)>,
    pub links: Vec<(String, String)>,
}

pub struct Comment {
    pub issue: i64,
    pub author: String,
    pub at: i64,
    pub body: Value,
}

pub struct Work {
    pub issue: i64,
    pub person: String,
    pub day: String,
    pub minutes: i32,
    pub note: String,
}

fn pieces(sized: Vec<(i64, i64)>) -> Vec<Vec<i64>> {
    let mut found: Vec<Vec<i64>> = Vec::new();
    let mut held = BYTES;
    for (id, bytes) in sized {
        let is_full = held + bytes > BYTES || found.last().is_none_or(|ids| ids.len() >= MOST);
        if is_full {
            found.push(Vec::new());
            held = 0;
        }
        held += bytes;
        if let Some(last) = found.last_mut() {
            last.push(id);
        }
    }
    found
}

fn sized(statement: &'static str, issues: &[i64]) -> Result<Vec<Vec<i64>>> {
    let mut found = Vec::new();
    for ids in issues.chunks(ISSUES_AT_ONCE) {
        let mut after = Some(0);
        while let Some(id) = after {
            let rows: Vec<(i64, i64)> = acloud::db::statement(statement)
                .bind(Json(json!(ids)))
                .bind(id)
                .rows()?;
            let is_full = rows.len() >= ROWS_AT_ONCE;
            after = rows.last().map(|(id, _)| *id).filter(|_| is_full);
            found.extend(rows);
        }
    }
    Ok(pieces(found))
}

pub fn cores(issues: &[i64]) -> Result<HashMap<i64, Core>> {
    let sight = Visible::load()?.sight();
    let mut found = HashMap::new();
    for ids in sized(SIZES, issues)? {
        let rows: Vec<(Json<Core>,)> = acloud::db::statement(CORE)
            .bind(Json(json!(ids)))
            .bind(sight.clone())
            .rows()?;
        found.extend(rows.into_iter().map(|(Json(core),)| (core.id, core)));
    }
    Ok(found)
}

pub fn comments(issues: &[i64]) -> Result<Vec<Comment>> {
    let mut found = Vec::new();
    for ids in sized(COMMENT_SIZES, issues)? {
        let rows: Vec<(i64, String, i64, Json<Value>)> = acloud::db::statement(COMMENTS)
            .bind(Json(json!(ids)))
            .rows()?;
        found.extend(rows.into_iter().map(|(issue, author, at, body)| Comment {
            issue,
            author,
            at,
            body: body.0,
        }));
    }
    Ok(found)
}

pub fn work(issues: &[i64]) -> Result<Vec<Work>> {
    let mut found = Vec::new();
    for ids in sized(WORK_SIZES, issues)? {
        let rows: Vec<(i64, String, String, i32, String)> =
            acloud::db::statement(WORK).bind(Json(json!(ids))).rows()?;
        found.extend(
            rows.into_iter()
                .map(|(issue, person, day, minutes, note)| Work {
                    issue,
                    person,
                    day,
                    minutes,
                    note,
                }),
        );
    }
    Ok(found)
}
