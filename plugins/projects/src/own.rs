use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access;
use crate::once;
use crate::tables::{Project, SecurityLevel};

const OWN: &str = r#"SELECT jsonb_build_object(
  'projects', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', p."id", 'key', p."key", 'name', p."name",
      'description', p."description", 'lead_id', p."lead_id", 'color', p."color", 'kind', p."kind",
      'issue_counter', p."issue_counter", 'created_by', p."created_by", 'created_at', p."created_at",
      'archived_at', p."archived_at", 'rights', p."rights", 'follows_id', p."follows_id")), '[]'::jsonb)
    FROM "project" p WHERE p."id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))),
  'levels', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', l."id", 'project_id', l."project_id",
      'name', l."name", 'least', l."least", 'people', l."people", 'standard', l."standard") ORDER BY l."name"), '[]'::jsonb)
    FROM "security_level" l WHERE l."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))),
  'stars', (SELECT coalesce(jsonb_agg(s."project_id"), '[]'::jsonb)
    FROM "project_star" s WHERE s."user_id" = $2))"#;

#[acloud::data]
#[derive(Clone)]
pub struct Own {
    pub projects: Vec<Project>,
    pub levels: Vec<SecurityLevel>,
    pub stars: Vec<i64>,
}

const KEY: &str = "own";

pub fn load(projects: &[i64]) -> Result<()> {
    let found: Option<(Json<Own>,)> = acloud::db::statement(OWN)
        .bind(Json(json!(projects)))
        .bind(access::person())
        .one()?;
    if let Some((Json(own),)) = found {
        once::put(KEY.to_owned(), own);
    }
    Ok(())
}

pub fn held() -> Option<Own> {
    once::get(KEY)
}
