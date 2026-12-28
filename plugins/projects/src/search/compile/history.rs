use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::QueryError;
use super::super::ast::{Field, Value, When};
use super::super::values::{instant, people_of, priority_of, text_of};
use super::leaf::is_day;
use super::pairs;
use super::scope::{Scope, set_of};
use crate::dates::DAY;
use crate::names::Names;

macro_rules! said {
    ($list:literal, $($value:tt)*) => {
        concat!(
            "$3 -> '", $list, "' ?| ARRAY[coalesce(lower(", $($value)*,
            "), ''), concat(i.\"project_id\", '\u{1f}', lower(", $($value)*, "))]"
        )
    };
}

macro_rules! now {
    () => {
        r#"CASE $2 WHEN 'status' THEN st."name"
          WHEN 'sprint' THEN sp."name" WHEN 'priority' THEN cast(i."priority" AS text)
          WHEN 'resolution' THEN i."resolution" ELSE i."assignee_id" END"#
    };
}

macro_rules! fewer {
    ($($found:tt)*) => {
        concat!(
            r#"WITH "found" AS ("#,
            $($found)*,
            r#"), "every" AS (SELECT i."id" FROM "issue" i
    WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])))
  SELECT CASE WHEN 2 * (SELECT count(*) FROM "found") > (SELECT count(*) FROM "every")
    THEN jsonb_build_object('others', true, 'ids', (SELECT coalesce(jsonb_agg(e."id"), '[]'::jsonb)
      FROM "every" e LEFT JOIN "found" f ON f."id" = e."id" WHERE f."id" IS NULL))
    ELSE jsonb_build_object('others', false, 'ids',
      (SELECT coalesce(jsonb_agg("id"), '[]'::jsonb) FROM "found")) END"#
        )
    };
}

const HELD: &str = fewer!(
    r#"SELECT DISTINCT h."id" FROM (
    SELECT a."issue_id" AS "id", a."actor_id" AS "actor" FROM "activity" a JOIN "issue" i ON i."id" = a."issue_id"
      WHERE a."field" = $2 AND "#,
    said!("values", "a.\"new_value\""),
    r#"
        AND a."at" <= cast($3 ->> 'until' AS bigint)
        AND NOT EXISTS (SELECT 1 FROM "activity" b WHERE b."issue_id" = a."issue_id"
          AND b."field" = $2 AND b."id" > a."id" AND b."at" <= cast($3 ->> 'from' AS bigint))
    UNION ALL
    SELECT a."issue_id", i."reporter_id" FROM "activity" a JOIN "issue" i ON i."id" = a."issue_id"
      WHERE a."field" = $2 AND "#,
    said!("values", "a.\"old_value\""),
    r#"
        AND i."created_at" <= cast($3 ->> 'until' AS bigint) AND a."at" > cast($3 ->> 'from' AS bigint)
        AND NOT EXISTS (SELECT 1 FROM "activity" b
          WHERE b."issue_id" = a."issue_id" AND b."field" = $2 AND b."id" < a."id")
    UNION ALL
    SELECT i."id", i."reporter_id"
      FROM "issue" i JOIN "status" st ON st."id" = i."status_id"
      LEFT JOIN "sprint" sp ON sp."id" = i."sprint_id"
      WHERE i."created_at" <= cast($3 ->> 'until' AS bigint)
        AND "#,
    said!("values", now!()),
    r#"
        AND NOT EXISTS (SELECT 1 FROM "activity" b WHERE b."issue_id" = i."id" AND b."field" = $2)
  ) h JOIN "issue" i ON i."id" = h."id"
  WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    AND (jsonb_array_length($3 -> 'by') = 0 OR $3 -> 'by' ? h."actor")"#
);

const EVER: &str = fewer!(
    r#"SELECT DISTINCT h."id" FROM (
    SELECT a."issue_id" AS "id" FROM "activity" a JOIN "issue" i ON i."id" = a."issue_id"
      WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND a."field" = $2
        AND (("#,
    said!("values", "a.\"new_value\""),
    r#"
            AND (jsonb_array_length($3 -> 'by') = 0 OR $3 -> 'by' ? a."actor_id"))
          OR ("#,
    said!("values", "a.\"old_value\""),
    r#" AND jsonb_array_length($3 -> 'by') = 0))
    UNION ALL
    SELECT i."id" FROM "issue" i JOIN "status" st ON st."id" = i."status_id"
      LEFT JOIN "sprint" sp ON sp."id" = i."sprint_id"
      WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
        AND "#,
    said!("values", now!()),
    r#"
        AND (jsonb_array_length($3 -> 'by') = 0 OR ($3 -> 'by' ? i."reporter_id" AND NOT EXISTS
          (SELECT 1 FROM "activity" b WHERE b."issue_id" = i."id" AND b."field" = $2)))
  ) h"#
);

const CHANGED: &str = concat!(
    r#"SELECT coalesce(jsonb_agg(DISTINCT a."issue_id"), '[]')
  FROM "activity" a JOIN "issue" i ON i."id" = a."issue_id"
  WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    AND a."field" = $2
    AND (jsonb_array_length($3 -> 'old') = 0 OR "#,
    said!("old", "a.\"old_value\""),
    r#")
    AND (jsonb_array_length($3 -> 'new') = 0 OR "#,
    said!("new", "a.\"new_value\""),
    r#")
    AND a."at" BETWEEN cast($3 ->> 'from' AS bigint) AND cast($3 ->> 'until' AS bigint)
    AND (jsonb_array_length($3 -> 'by') = 0 OR $3 -> 'by' ? a."actor_id")"#
);

fn unknown() -> acloud::Error {
    QueryError::new(
        "the history of this field cannot be searched",
        "Der Verlauf dieses Felds kann nicht durchsucht werden",
        0,
    )
    .into()
}

fn recorded(field: Field) -> Result<&'static str> {
    Ok(match field {
        Field::Status => "status",
        Field::Assignee => "assignee",
        Field::Priority => "priority",
        Field::Sprint => "sprint",
        Field::Resolution => "resolution",
        _ => return Err(unknown()),
    })
}

fn noted(field: Field) -> Result<&'static str> {
    Ok(match field {
        Field::Type => "type",
        Field::Summary => "summary",
        Field::Description => "description",
        Field::Labels => "labels",
        Field::Parent => "parent",
        Field::Points => "points",
        Field::Due => "dueDate",
        Field::Start => "startDate",
        Field::Component => "components",
        Field::FixVersion => "fixVersions",
        Field::AffectedVersion => "affectedVersions",
        Field::Flagged => "flag",
        other => return recorded(other),
    })
}

fn people(values: &[Value]) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for value in values {
        found.extend(people_of(value)?);
    }
    Ok(found)
}

fn spelled(field: Field, values: &[Value]) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for value in values {
        match (field, value) {
            (_, Value::Empty) => found.push(String::new()),
            (Field::Priority, value) => found.push(priority_of(text_of(value)?)?.to_string()),
            (Field::Assignee, value) => {
                let ids = people_of(value)?;
                let names = Names::load(ids.iter().cloned())?;
                found.extend(ids.iter().filter_map(|id| names.get(id)));
                found.extend(ids);
            }
            (_, value) => found.push(text_of(value)?.to_owned()),
        }
    }
    Ok(found.iter().map(|text| text.to_lowercase()).collect())
}

fn span(when: &When, now: i64) -> Result<(i64, i64)> {
    let last = |value: &Value| if is_day(value) { DAY - 1 } else { 0 };
    let from = match &when.from {
        None => 0,
        Some((value, true)) => instant(value, now)?,
        Some((value, false)) => instant(value, now)? + last(value) + 1,
    };
    let until = match &when.until {
        None => now + DAY,
        Some((value, true)) => instant(value, now)? + last(value),
        Some((value, false)) => instant(value, now)? - 1,
    };
    Ok((from, until))
}

#[acloud::data]
pub struct Held {
    pub others: bool,
    pub ids: Vec<i64>,
}

pub struct History<'a> {
    pub scope: &'a Scope<'a>,
    pub now: i64,
}

const APART: char = '\u{1f}';

impl History<'_> {
    fn words(&self, field: Field, values: &[Value]) -> Result<Vec<String>> {
        let mut words = spelled(field, values)?;
        if matches!(field, Field::Status) {
            let paired = pairs::found(self.scope, &words)?;
            let there = |status: pairs::Paired| format!("{}{APART}{}", status.project, status.name);
            words.extend(paired.into_iter().map(there));
        }
        Ok(words)
    }

    pub fn was(&self, field: Field, values: &[Value], when: &When) -> Result<Held> {
        let name = recorded(field)?;
        let (from, until) = span(when, self.now)?;
        let asked = json!({
            "values": self.words(field, values)?, "from": from, "until": until, "by": people(&when.by)?,
        });
        let statement = match (&when.from, &when.until) {
            (None, None) => EVER,
            _ => HELD,
        };
        let found: Option<(Json<Held>,)> = acloud::db::statement(statement)
            .bind(self.scope.projects())
            .bind(name.to_owned())
            .bind(Json(asked))
            .one()?;
        found.map(|(Json(held),)| held).ok_or_else(unknown)
    }

    pub fn changed(
        &self,
        field: Field,
        (old, new): (&[Value], &[Value]),
        when: &When,
    ) -> Result<BTreeSet<String>> {
        let name = noted(field)?;
        let (from, until) = span(when, self.now)?;
        let asked = json!({
            "old": self.words(field, old)?, "new": self.words(field, new)?,
            "from": from, "until": until, "by": people(&when.by)?,
        });
        set_of(
            acloud::db::statement(CHANGED)
                .bind(self.scope.projects())
                .bind(name.to_owned())
                .bind(Json(asked)),
        )
    }
}
