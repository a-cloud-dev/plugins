mod tell;

use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::history::noting;
use crate::order::ORDER;
use crate::parts;
use crate::shelf::{is_day, keep_past, open_ones, paper_of};

pub use tell::{is_waiting, tell_some};

const FURTHEST: i64 = 365;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    pub day: String,
    pub ahead: Option<i64>,
    pub done: bool,
}

#[data]
#[derive(Clone, Debug, Default)]
pub struct Setting {
    pub ids: Vec<i64>,
    pub day: String,
    pub ahead: Option<i64>,
    pub done: bool,
}

#[data]
#[derive(Clone, Debug)]
pub struct Set {
    pub document: i64,
    pub day: String,
    pub ahead: Option<i64>,
    pub zone: String,
    pub done: bool,
}

macro_rules! next_moment {
    ($day:literal, $ahead:literal, $zone:literal) => {
        concat!(
            "(SELECT min(m.at) FROM (VALUES ((",
            $day,
            "::date - ",
            $ahead,
            "::int + time '08:00') AT TIME ZONE ",
            $zone,
            "), ((",
            $day,
            "::date + time '08:00') AT TIME ZONE ",
            $zone,
            ")) AS m(at) WHERE m.at > now() AND ",
            $ahead,
            " IS NOT NULL)"
        )
    };
}
pub(crate) use next_moment;

const PUT: &str = concat!(
    r#"INSERT INTO "deadline" ("document", "day", "ahead", "zone", "is_done", "at")
       SELECT d."id", n."day", n."ahead", n."zone", n."done", CASE WHEN NOT n."done" THEN "#,
    next_moment!(r#"n."day""#, r#"n."ahead""#, r#"n."zone""#),
    r#" END FROM (SELECT (e.one->>'document')::bigint AS "document", e.one->>'day' AS "day",
                      (e.one->>'ahead')::bigint AS "ahead", e.one->>'zone' AS "zone",
                      (e.one->>'done')::boolean AS "done"
                  FROM jsonb_array_elements($2) AS e(one)) n
       JOIN "document" d ON d."id" = n."document" WHERE d."person" = $1
       ON CONFLICT ("document") DO UPDATE SET "day" = excluded."day", "ahead" = excluded."ahead",
           "zone" = excluded."zone", "is_done" = excluded."is_done", "at" = excluded."at""#
);

pub fn put(person: &str, all: Vec<Set>) -> Result<()> {
    statement(PUT)
        .bind(person.to_owned())
        .bind(Json(all))
        .execute()
        .map(|_| ())
}

pub fn clear(person: &str, ids: &[i64]) -> Result<()> {
    statement(
        r#"DELETE FROM "deadline" USING "document" d WHERE d."id" = "deadline"."document"
           AND d."person" = $1
           AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .execute()
    .map(|_| ())
}

#[cfg(feature = "assistants")]
pub fn on_day(document: i64, day: String) -> Setting {
    Setting {
        ids: vec![document],
        day,
        ahead: Some(0),
        done: false,
    }
}

fn is_there(day: &str) -> bool {
    let mut parts = day.split('-').filter_map(|part| part.parse::<u32>().ok());
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        2 => 28 + u32::from(is_leap),
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    year > 0 && day <= last
}

pub fn set(wanted: &Setting) -> Result<Option<i64>> {
    let me = me()?;
    let day = wanted.day.trim();
    let ids = open_ones(&wanted.ids)?;
    let past = keep_past(&ids, day.is_empty())?;
    if let [id] = ids.as_slice() {
        paper_of(*id)?;
    }
    if day.is_empty() {
        noting(&me.id, &ids, || clear(&me.id, &ids))?;
        return parts::tell(ORDER, "").map(|()| past);
    }
    if !is_day(day) || !is_there(day) {
        return Err(Error::invalid("this is no date"));
    }
    if wanted
        .ahead
        .is_some_and(|days| !(0..=FURTHEST).contains(&days))
    {
        return Err(Error::invalid("a reminder comes 0 to 365 days before"));
    }
    let zone = me.time_zone.unwrap_or_else(|| "UTC".to_owned());
    let all = ids.iter().map(|id| Set {
        document: *id,
        day: day.to_owned(),
        ahead: wanted.ahead,
        zone: zone.clone(),
        done: wanted.done,
    });
    noting(&me.id, &ids, || put(&me.id, all.collect()))?;
    parts::tell(ORDER, "").map(|()| past)
}

pub fn dues(ids: &[i64]) -> Result<BTreeMap<i64, Due>> {
    let rows: Vec<(i64, String, Option<i64>, bool)> = statement(
        r#"SELECT "document", "day", "ahead", "is_done" FROM "deadline"
           WHERE "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids.to_vec()))
    .rows()?;
    let dues = rows
        .into_iter()
        .map(|(id, day, ahead, done)| (id, Due { day, ahead, done }));
    Ok(dues.collect())
}

#[cfg(test)]
mod tests {
    use super::is_there;

    #[test]
    fn only_days_that_exist_are_deadlines() {
        assert!(
            ["2028-02-29", "2026-12-31", "2026-04-30"]
                .into_iter()
                .all(is_there)
        );
        assert!(
            !["2026-02-29", "2026-04-31", "0000-01-01"]
                .into_iter()
                .any(is_there)
        );
    }
}
