use std::collections::HashMap;

use acloud::db;
use acloud::prelude::*;

use crate::profile::{self, Position};
use crate::state::{Look, Looks};
use crate::write::{Deed, Wanted};

const AT_ONCE: usize = 500;
const MOST_BYTES: usize = 400_000;
const FRESH: &str = r#"INSERT INTO "seat"
    ("chart", "title", "department", "place", "roles", "gone")
    SELECT $1, '', '', '', jsonb_build_array(), false FROM jsonb_array_elements($2) RETURNING "id""#;
const LEAVE: &str = r#"DELETE FROM "holder" WHERE "chart" = $1 AND "seat" IN
    (SELECT ("one"->>'seat')::bigint FROM jsonb_array_elements(($2::text)::jsonb) AS "one")"#;
const SEATS: &str = r#"UPDATE "seat" SET "title" = n."title", "department" = n."department",
    "place" = n."place", "lead" = n."lead", "second" = n."second", "deputy" = n."deputy",
    "roles" = n."roles", "gone" = n."gone"
    FROM (SELECT ("one"->>'seat')::bigint AS "id", "one"->'after'->>'title' AS "title",
      "one"->'after'->>'department' AS "department", "one"->'after'->>'place' AS "place",
      ("one"->'after'->>'lead')::bigint AS "lead",
      ("one"->'after'->>'second')::bigint AS "second",
      ("one"->'after'->>'deputy')::bigint AS "deputy", "one"->'after'->'roles' AS "roles",
      ("one"->'after'->>'gone')::boolean AS "gone"
      FROM jsonb_array_elements(($2::text)::jsonb) AS "one") AS n
    WHERE "seat"."id" = n."id" AND "seat"."chart" = $1"#;
const HOLDERS: &str = r#"INSERT INTO "holder"
    ("chart", "seat", "rank", "person", "name", "address", "phone", "place", "since")
    SELECT $1, n."seat", n."rank", n."who"->>'person',
      n."who"->>'name', n."who"->>'address', n."who"->>'phone', n."who"->>'place',
      n."who"->>'since'
    FROM (SELECT ("one"->>'seat')::bigint AS "seat", "held"."who", "held"."rank"
      FROM jsonb_array_elements(($2::text)::jsonb) AS "one",
        jsonb_array_elements("one"->'after'->'holders') WITH ORDINALITY AS "held"("who", "rank"))
      AS n ORDER BY n."seat", n."rank""#;
const CHANGES: &str = r#"INSERT INTO "change"
    ("chart", "step", "action", "by", "by_name", "at", "undone", "seat", "before", "after")
    SELECT $1, $3, $4, $5, $6, $7, false, ("one"->>'seat')::bigint,
      nullif("one"->'before', 'null'::jsonb), "one"->'after'
    FROM jsonb_array_elements(($2::text)::jsonb) AS "one""#;

#[data]
struct Line {
    seat: i64,
    before: Option<Look>,
    after: Look,
}

pub fn fresh(chart: Id, changes: &mut [Wanted]) -> Result<Vec<i64>> {
    let asked: Vec<i64> = changes
        .iter()
        .map(|one| one.seat)
        .filter(|seat| *seat <= 0)
        .collect();
    let mut made = Vec::with_capacity(asked.len());
    for part in asked.chunks(AT_ONCE) {
        let rows = db::statement(FRESH).bind(chart).bind(Json(part.to_vec()));
        made.extend(rows.rows::<(Id,)>()?.into_iter().map(|(id,)| id.get()));
    }
    made.sort_unstable();
    let ids: HashMap<i64, i64> = asked.into_iter().zip(made.iter().copied()).collect();
    let settle = |id: i64| ids.get(&id).copied().unwrap_or(id);
    for one in changes {
        one.seat = settle(one.seat);
        one.look.lead = one.look.lead.map(settle);
        one.look.second = one.look.second.map(settle);
        one.look.deputy = one.look.deputy.map(settle);
    }
    Ok(made)
}

fn parts(lines: impl Iterator<Item = Line>) -> Result<Vec<String>> {
    let mut parts: Vec<String> = Vec::new();
    let mut open = String::new();
    for (at, line) in lines.enumerate() {
        let line = acloud::serde_json::to_string(&line)
            .map_err(|_| Error::internal("a position cannot be written down"))?;
        if open.len() + line.len() > MOST_BYTES || (at % AT_ONCE == 0 && at > 0) {
            parts.push(format!("[{open}]"));
            open.clear();
        }
        if !open.is_empty() {
            open.push(',');
        }
        open.push_str(&line);
    }
    parts.push(format!("[{open}]"));
    parts.retain(|part| part != "[]");
    Ok(parts)
}

pub fn store(chart: Id, deed: &Deed, mut before: Looks, after: Vec<Wanted>) -> Result<()> {
    let positions = positions(&after);
    let lines = after.into_iter().map(|one| Line {
        before: before.remove(&one.seat),
        seat: one.seat,
        after: one.look,
    });
    let at = Timestamp::now();
    for part in parts(lines)? {
        for statement in [LEAVE, SEATS, HOLDERS] {
            db::statement(statement)
                .bind(chart)
                .bind(part.clone())
                .execute()?;
        }
        db::statement(CHANGES)
            .bind(chart)
            .bind(part)
            .bind(deed.step.clone())
            .bind(deed.action.to_owned())
            .bind(deed.by.clone())
            .bind(deed.by_name.clone())
            .bind(at)
            .execute()?;
    }
    profile::set(chart, positions)
}

fn positions(after: &[Wanted]) -> Vec<Position> {
    let all = after.iter().flat_map(|one| {
        let people = one.look.holders.iter();
        let people = people.filter_map(|sitting| sitting.person.clone());
        people.map(|person| Position {
            person,
            title: one.look.title.clone(),
            department: one.look.department.clone(),
        })
    });
    all.collect()
}
