use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::QueryError;
use crate::access::{Level, Visible};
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
    Level,
    ComponentLead,
    ProjectLead,
    Security,
    Team,
}

macro_rules! listed {
    ($table:literal, $value:literal) => {
        concat!(
            r#"SELECT cast("id" AS text) FROM ""#,
            $table,
            r#"" WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND "#,
            $value,
            " IN (SELECT jsonb_array_elements_text($2))"
        )
    };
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
            Self::Type => listed!("issue_type", r#"lower("name")"#),
            Self::Status => listed!("status", r#"lower("name")"#),
            Self::Category => listed!("status", r#""category""#),
            Self::Component => listed!("component", r#"lower("name")"#),
            Self::Version => listed!("fix_version", r#"lower("name")"#),
            Self::Sprint => listed!("sprint", r#"lower("name")"#),
            Self::Security => listed!("security_level", r#"lower("name")"#),
            Self::Level => listed!("issue_type", r#"cast("level" AS text)"#),
            Self::ComponentLead => listed!("component", r#""lead_id""#),
            Self::SprintState => listed!("sprint", r#""state""#),
            Self::ProjectLead => {
                r#"SELECT cast("id" AS text) FROM "project"
                WHERE "id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
                  AND "lead_id" IN (SELECT jsonb_array_elements_text($2))"#
            }
            Self::Team => {
                r#"SELECT cast("id" AS text) FROM "team"
                WHERE $1 IS NOT NULL AND lower("name") IN (SELECT jsonb_array_elements_text($2))"#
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

    pub fn visible(&self) -> &Visible {
        self.visible
    }

    pub fn held(&self, roles: &[String]) -> Result<BTreeSet<String>> {
        let role = roles.first().map(|role| role.to_lowercase());
        let level = match role.as_deref().map(|role| role.trim_end_matches('s')) {
            Some("administrator" | "admin") => Level::Admin,
            Some("member") => Level::Member,
            Some("viewer") => Level::Viewer,
            _ => {
                return Err(QueryError::new(
                    "the roles are Administrators, Members and Viewers",
                    "Die Rollen heißen Administrators, Members und Viewers",
                    0,
                )
                .into());
            }
        };
        let levels = self.visible.levels.iter();
        Ok(levels
            .filter(|(_, held)| *held == level)
            .map(|(id, _)| id.to_string())
            .collect())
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
