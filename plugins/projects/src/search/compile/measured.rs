use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::ast::{Field, Op, Value};
use super::super::values::{minutes_of, moment, number_of, text_of};
use super::Clauses;
use super::leaf::{Leaf, is_day, pattern, unfit};
use super::scope::{Scope, set_of};
use super::ties;
use crate::access;
use crate::dates::{self, DAY};
use crate::zone;

macro_rules! within {
    ($found:literal) => {
        concat!(
            r#"WITH "mine" AS (SELECT i."id", i."original_estimate" FROM "issue" i
    WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))),
  "held" ("id", "at") AS ("#,
            $found,
            r#") SELECT coalesce(jsonb_agg(h."id"), '[]') FROM "held" h
  WHERE cast(h."at" AS double precision) BETWEEN $2 AND $3 AND $4 IS NOT NULL"#
        )
    };
}

const WATCHERS: &str = within!(r#"SELECT "issue_id", count(*) FROM "watcher" GROUP BY "issue_id""#);
const VOTES: &str = within!(r#"SELECT "issue_id", count(*) FROM "vote" GROUP BY "issue_id""#);
const FILES: &str = within!(r#"SELECT "issue_id", count(*) FROM "attachment" GROUP BY "issue_id""#);
const VIEWED: &str = within!(
    r#"SELECT m."id", max(v."viewed_at") FROM "mine" m
    JOIN "issue_view" v ON v."issue_id" = m."id" AND v."user_id" = cast($4 AS text) GROUP BY m."id""#
);
const SPENT: &str = within!(
    r#"SELECT m."id", sum(w."minutes") FROM "mine" m JOIN "worklog" w ON w."issue_id" = m."id" GROUP BY m."id""#
);
const RATIO: &str = within!(
    r#"SELECT m."id", 100.0 * coalesce(sum(w."minutes"), 0) / m."original_estimate" FROM "mine" m
    LEFT JOIN "worklog" w ON w."issue_id" = m."id" WHERE m."original_estimate" > 0 GROUP BY m."id", m."original_estimate""#
);
const CATEGORY: &str = within!(
    r#"SELECT c."issue_id", max(c."at") FROM (SELECT l."issue_id", l."at", l."category",
      lag(l."category") OVER (PARTITION BY l."issue_id" ORDER BY l."at", l."id") AS "before"
      FROM "status_log" l JOIN "mine" m ON m."id" = l."issue_id") c
    WHERE c."before" IS DISTINCT FROM c."category" GROUP BY c."issue_id""#
);

const LOGGED_ON: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]') FROM "worklog"
  WHERE "worked_on" COLLATE "C" BETWEEN $1 AND $2"#;
const LOGGED_BY: &str =
    r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]') FROM "worklog" WHERE $1 ? "user_id""#;
const NOTED: &str =
    r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]') FROM "worklog" WHERE "note" ILIKE $1"#;
const SAID: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]') FROM "comment" WHERE "audience" IS NULL"#;

fn text(field: Field) -> Option<&'static str> {
    Some(match field {
        Field::Watchers => WATCHERS,
        Field::Votes => VOTES,
        Field::Files => FILES,
        Field::Viewed => VIEWED,
        Field::Spent => SPENT,
        Field::Ratio => RATIO,
        Field::CategoryChanged => CATEGORY,
        _ => return None,
    })
}

pub fn is_measured(field: Field) -> bool {
    field == Field::LoggedOn || (field != Field::Files && text(field).is_some())
}

fn between(scope: &Scope<'_>, field: Field, low: f64, high: f64) -> Result<BTreeSet<String>> {
    if field == Field::LoggedOn {
        let day = |at: f64| match at {
            at if at <= 0.0 => "0000".to_owned(),
            at if at >= f64::MAX => "9999-99".to_owned(),
            at => dates::date_text(at as i64),
        };
        let asked = acloud::db::statement(LOGGED_ON).bind(day(low));
        return set_of(asked.bind(day(high)));
    }
    let text = text(field)
        .ok_or_else(|| unfit("this field has no amount", "Dieses Feld hat keine Menge"))?;
    set_of(
        acloud::db::statement(text)
            .bind(scope.projects())
            .bind(low)
            .bind(high)
            .bind(access::person()),
    )
}

fn span(field: Field, op: Op, value: &Value, now: i64) -> Result<(f64, f64)> {
    let (low, high) = match field {
        Field::Spent => {
            let at = minutes_of(value)?;
            (at, at)
        }
        Field::Viewed | Field::CategoryChanged | Field::LoggedOn => {
            let at = moment(value, now)?;
            let whole = op == Op::Eq || is_day(value) || field == Field::LoggedOn;
            let back = if field == Field::LoggedOn {
                0
            } else {
                zone::offset()
            };
            let first = at.div_euclid(DAY) * DAY - back;
            match whole {
                true => (first as f64, (first + DAY - 1) as f64),
                false => ((at - back) as f64, (at - back) as f64),
            }
        }
        _ => {
            let at = number_of(value)?;
            (at, at)
        }
    };
    let next = if field == Field::Ratio {
        f64::EPSILON * 1e6
    } else {
        1.0
    };
    Ok(match op {
        Op::Gt => (high + next, f64::MAX),
        Op::Ge => (low, f64::MAX),
        Op::Lt => (f64::MIN, low - next),
        Op::Le => (f64::MIN, high),
        _ => (low, high),
    })
}

pub fn ordered(leaf: &Leaf<'_>, field: Field, op: Op, value: &Value) -> Result<Clauses> {
    let (low, high) = span(field, op, value, leaf.now)?;
    let counts = matches!(field, Field::Watchers | Field::Votes);
    if !counts || low > 0.0 || high < 0.0 {
        return Ok(leaf.set("id", between(leaf.scope, field, low, high)?));
    }
    let opposite = Leaf {
        negated: !leaf.negated,
        ..*leaf
    };
    let more = between(leaf.scope, field, high + 1.0, f64::MAX)?;
    Ok(opposite.set("id", more))
}

pub fn equal(leaf: &Leaf<'_>, field: Field, values: &[Value]) -> Result<Clauses> {
    let mut found: Clauses = if leaf.negated {
        vec![Vec::new()]
    } else {
        Vec::new()
    };
    for value in values {
        let part = ordered(leaf, field, Op::Eq, value)?;
        found = match leaf.negated {
            true => super::cross(found, part)?,
            false => super::either(found, part)?,
        };
    }
    Ok(found)
}

pub fn filled(scope: &Scope<'_>, field: Field) -> Result<Option<BTreeSet<String>>> {
    Ok(Some(match field {
        Field::Comment => set_of(acloud::db::statement(SAID))?,
        Field::LinkType => ties::any()?,
        Field::LoggedOn | Field::LoggedBy | Field::LoggedNote => {
            between(scope, Field::Spent, f64::MIN, f64::MAX)?
        }
        Field::Watchers | Field::Votes | Field::CategoryChanged => return Ok(None),
        field if text(field).is_some() => between(scope, field, f64::MIN, f64::MAX)?,
        _ => return Ok(None),
    }))
}

pub fn logged_by(people: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    set_of(acloud::db::statement(LOGGED_BY).bind(Json(json!(people))))
}

pub fn noted(value: &Value) -> Result<BTreeSet<String>> {
    set_of(acloud::db::statement(NOTED).bind(pattern(text_of(value)?)))
}
