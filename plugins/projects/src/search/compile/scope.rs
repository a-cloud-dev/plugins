use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::Visible;
use crate::own;

pub enum Named {
    Project,
    Type,
    Status,
    Category,
    Component,
    Version,
    Sprint,
    SprintState,
    Released,
    Security,
    Team,
}

impl Named {
    fn text(&self) -> &'static str {
        match self {
            Self::Project => {
                r#"SELECT cast("id" AS text) FROM "project"
                WHERE "id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND (lower("key") IN (SELECT jsonb_array_elements_text($2))
                    OR lower("name") IN (SELECT jsonb_array_elements_text($2)))"#
            }
            Self::Type => {
                r#"SELECT cast("id" AS text) FROM "issue_type"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Status => {
                r#"SELECT cast("id" AS text) FROM "status"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Category => {
                r#"SELECT cast("id" AS text) FROM "status"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND "category" IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Component => {
                r#"SELECT cast("id" AS text) FROM "component"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Version => {
                r#"SELECT cast("id" AS text) FROM "fix_version"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Sprint => {
                r#"SELECT cast("id" AS text) FROM "sprint"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Security => {
                r#"SELECT cast("id" AS text) FROM "security_level"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Team => {
                r#"SELECT cast("id" AS text) FROM "team"
                WHERE $1 IS NOT NULL AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Released => {
                r#"SELECT cast("id" AS text) FROM "fix_version"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND cast("released" AS text) IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::SprintState => {
                r#"SELECT cast("id" AS text) FROM "sprint"
                WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND "state" IN (SELECT jsonb_array_elements_text($2))"#
            }
        }
    }
}

pub fn set_of(asked: acloud::db::Statement) -> Result<BTreeSet<String>> {
    let found: Option<(Json<Vec<i64>>,)> = asked.one()?;
    let ids = found.map(|(Json(ids),)| ids).unwrap_or_default();
    Ok(ids.into_iter().map(|id| id.to_string()).collect())
}

const KEYS: &str = concat!(
    r#"SELECT cast(i."id" AS text) FROM "issue" i
    JOIN "project" p ON p."id" = i."project_id"
    WHERE i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))
      AND i."number" = ANY(cast(replace(replace(cast($2 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND lower(concat(p."key", '-', i."number")) IN (SELECT jsonb_array_elements_text($3))"#,
    seen!("i", "$1")
);

pub struct Scope<'a> {
    visible: &'a Visible,
}

impl<'a> Scope<'a> {
    pub fn new(visible: &'a Visible) -> Self {
        Self { visible }
    }

    pub fn projects(&self) -> Json<acloud::serde_json::Value> {
        self.visible.parameter()
    }

    pub fn ids(&self, named: Named, names: &[String]) -> Result<BTreeSet<String>> {
        if names.is_empty() {
            return Ok(BTreeSet::new());
        }
        if let (Named::Project, Some(own)) = (&named, own::held()) {
            let named = |word: &str| names.contains(&word.to_lowercase());
            let fitting = own
                .projects
                .iter()
                .filter(|p| self.visible.ids.contains(&p.id.get()));
            return Ok(fitting
                .filter(|p| named(&p.key) || named(&p.name))
                .map(|p| p.id.get().to_string())
                .collect());
        }
        let found: Vec<(String,)> = acloud::db::statement(named.text())
            .bind(self.visible.parameter())
            .bind(Json(json!(names)))
            .rows()?;
        Ok(found.into_iter().map(|(id,)| id).collect())
    }

    pub fn issues(&self, keys: &[String]) -> Result<BTreeSet<String>> {
        let numbers: Vec<i64> = keys
            .iter()
            .filter_map(|key| key.rsplit_once('-')?.1.parse().ok())
            .collect();
        if numbers.is_empty() {
            return Ok(BTreeSet::new());
        }
        let found: Vec<(String,)> = acloud::db::statement(KEYS)
            .bind(self.visible.sight())
            .bind(Json(json!(numbers)))
            .bind(Json(json!(keys)))
            .rows()?;
        Ok(found.into_iter().map(|(id,)| id).collect())
    }
}
