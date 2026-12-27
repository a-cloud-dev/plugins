use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Value as Data, json};

use super::super::QueryError;
use super::super::ast::{Func, Op, Value};
use super::super::values::{moment, number_of, people_of, text_of};
use super::leaf::pattern;
use super::scope::{Scope, set_of};
use crate::{dates, pairs, zone};

const FIELDS: &str = r#"SELECT "id", "kind" FROM "custom_field"
    WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND lower("name") = $2 ORDER BY "id""#;

const FILLED: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT v."issue_id"), '[]')
  FROM "issue_value" v WHERE v."field_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#;

const LISTED: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT v."issue_id"), '[]')
  FROM "issue_value" v WHERE v."field_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    AND cast(lower(cast(CASE left(cast(v."value" AS text), 1) WHEN '[' THEN v."value"
      ELSE jsonb_build_array(v."value" #>> '{}') END AS text)) AS jsonb)
      ?| ARRAY(SELECT jsonb_array_elements_text($2))"#;

const UNDER: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT v."issue_id"), '[]')
  FROM "issue_value" v JOIN jsonb_array_elements_text($2) AS w("name")
    ON lower(v."value" #>> '{}') = w."name" OR left(lower(v."value" #>> '{}'), char_length(w."name") + 3) = w."name" || ' → '
  WHERE v."field_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#;

const SPELLED: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT v."issue_id"), '[]')
  FROM "issue_value" v WHERE v."field_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND lower(v."value" #>> '{}') LIKE $2"#;

const NUMBERS: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT v."issue_id"), '[]')
  FROM "issue_value" v WHERE CASE WHEN v."field_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    THEN cast(v."value" #>> '{}' AS double precision) BETWEEN $2 AND $3 ELSE false END"#;

const DAYS: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT v."issue_id"), '[]')
  FROM "issue_value" v WHERE v."field_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    AND (v."value" #>> '{}') COLLATE "C" BETWEEN $2 AND $3"#;

pub struct Own {
    ids: Vec<i64>,
    kind: String,
}

fn unfit() -> acloud::Error {
    QueryError::new(
        "this comparison does not fit the field",
        "Dieser Vergleich passt nicht zum Feld",
        0,
    )
    .into()
}

impl Own {
    pub fn find(scope: &Scope<'_>, name: &str) -> Result<Self> {
        let found: Vec<(i64, String)> = acloud::db::statement(FIELDS)
            .bind(scope.projects())
            .bind(name.to_owned())
            .rows()?;
        let kind = found.first().map(|(_, kind)| kind.clone()).ok_or_else(|| {
            QueryError::new(
                format!("unknown field {name}"),
                format!("Unbekanntes Feld {name}"),
                0,
            )
        })?;
        let alike = found.into_iter().filter(|(_, other)| *other == kind);
        Ok(Self {
            ids: alike.map(|(id, _)| id).collect(),
            kind,
        })
    }

    pub fn exists(scope: &Scope<'_>, name: &str) -> Result<bool> {
        let found: Vec<(i64, String)> = acloud::db::statement(FIELDS)
            .bind(scope.projects())
            .bind(name.to_owned())
            .rows()?;
        Ok(!found.is_empty())
    }

    pub fn parameter(&self) -> Json<Data> {
        Json(json!(self.ids))
    }

    pub fn filled(&self) -> Result<BTreeSet<String>> {
        set_of(acloud::db::statement(FILLED).bind(self.parameter()))
    }

    pub fn equal(&self, values: &[Value], now: i64) -> Result<BTreeSet<String>> {
        if matches!(self.kind.as_str(), "number" | "date" | "moment") {
            let mut found = BTreeSet::new();
            for value in values {
                found.extend(self.ordered(Op::Eq, value, now)?);
            }
            return Ok(found);
        }
        if self.kind == "cascade" {
            return self.paired(values);
        }
        let mut names = Vec::new();
        for value in values {
            match self.kind == "user" || self.kind == "people" {
                true => names.extend(people_of(value)?),
                false => names.push(text_of(value)?.to_owned()),
            }
        }
        self.listed(&names)
    }

    fn listed(&self, names: &[String]) -> Result<BTreeSet<String>> {
        let names: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
        set_of(
            acloud::db::statement(LISTED)
                .bind(self.parameter())
                .bind(Json(json!(names))),
        )
    }

    fn paired(&self, values: &[Value]) -> Result<BTreeSet<String>> {
        let (mut alone, mut under) = (Vec::new(), Vec::new());
        for value in values {
            match value {
                Value::Func(Func::CascadeOption, told) => match told.as_slice() {
                    [first] => under.push(first.clone()),
                    [first, none] if none.eq_ignore_ascii_case("none") => alone.push(first.clone()),
                    [first, second] => alone.push(format!("{first} → {second}")),
                    _ => return Err(unfit()),
                },
                value => under.push(pairs::spelled(text_of(value)?)),
            }
        }
        let under: Vec<String> = under.iter().map(|name| name.to_lowercase()).collect();
        let mut found = self.listed(&alone)?;
        found.extend(set_of(
            acloud::db::statement(UNDER)
                .bind(self.parameter())
                .bind(Json(json!(under))),
        )?);
        Ok(found)
    }

    pub fn contains(&self, value: &Value) -> Result<BTreeSet<String>> {
        set_of(
            acloud::db::statement(SPELLED)
                .bind(self.parameter())
                .bind(pattern(text_of(value)?)),
        )
    }

    fn between(&self, low: String, high: String) -> Result<BTreeSet<String>> {
        set_of(
            acloud::db::statement(DAYS)
                .bind(self.parameter())
                .bind(low)
                .bind(high),
        )
    }

    pub fn ordered(&self, op: Op, value: &Value, now: i64) -> Result<BTreeSet<String>> {
        match self.kind.as_str() {
            "number" => {
                let at = number_of(value)?;
                let (low, high) = match op {
                    Op::Gt => (at.next_up(), f64::MAX),
                    Op::Ge => (at, f64::MAX),
                    Op::Lt => (f64::MIN, at.next_down()),
                    Op::Le => (f64::MIN, at),
                    _ => (at, at),
                };
                set_of(
                    acloud::db::statement(NUMBERS)
                        .bind(self.parameter())
                        .bind(low)
                        .bind(high),
                )
            }
            "date" => {
                let at = moment(value, now)?;
                let day = |shift: i64| dates::date_text(at + shift * dates::DAY);
                let (first, last) = ("0000".to_owned(), "9999-99".to_owned());
                let (low, high) = match op {
                    Op::Gt => (day(1), last),
                    Op::Ge => (day(0), last),
                    Op::Lt => (first, day(-1)),
                    Op::Le => (first, day(0)),
                    _ => (day(0), day(0)),
                };
                self.between(low, high)
            }
            "moment" => {
                let at = moment(value, now)?;
                let whole = if at % dates::DAY == 0 { dates::DAY } else { 60 };
                let at = at - zone::offset();
                let (first, last) = ("0000".to_owned(), "9999".to_owned());
                let (low, high) = match op {
                    Op::Gt => (dates::moment_text(at + whole), last),
                    Op::Ge => (dates::moment_text(at), last),
                    Op::Lt => (first, dates::moment_text(at - 60)),
                    Op::Le => (first, dates::moment_text(at + whole - 60)),
                    _ => (dates::moment_text(at), dates::moment_text(at + whole - 60)),
                };
                self.between(low, high)
            }
            _ => Err(unfit()),
        }
    }
}
