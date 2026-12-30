use acloud::prelude::*;
use acloud::{blobs, db};

use super::Calendar;
use super::events::raw_text;
use super::now;
use super::ringing::{self, Ring};

const KEPT_SECONDS: i64 = 30 * 86_400;
const KEPT_CHANGES: i64 = 10_000;
const AT_ONCE: usize = 200;

type Row = (Id, Id, String, String, String, String, i64, i64, i64);

pub struct Due {
    pub id: Id,
    pub calendar: Id,
    pub person: String,
    pub uid: String,
    pub title: String,
    pub rings: Vec<Ring>,
    pub data: String,
    pub own: String,
}

pub fn forget_old_changes() -> Result<()> {
    db::statement(
        r#"WITH "old" AS (
             DELETE FROM "gone" g USING "calendar" c
             WHERE c."id" = g."calendar" AND (g."at" < $1 OR g."seq" <= c."seq" - $2)
             RETURNING g."calendar", g."seq")
           UPDATE "calendar" c SET "forgotten" = greatest(c."forgotten", m."seq")
           FROM (SELECT "calendar", max("seq") AS "seq" FROM "old" GROUP BY "calendar") m
           WHERE c."id" = m."calendar""#,
    )
    .bind(now() - KEPT_SECONDS)
    .bind(KEPT_CHANGES)
    .execute()?;
    db::statement(r#"DELETE FROM "message" WHERE "at" < $1"#)
        .bind(now() - KEPT_SECONDS)
        .execute()
        .map(drop)
}

pub fn forget_person(person: &str) -> Result<()> {
    for statement in [
        r#"DELETE FROM "message" WHERE "person" = $1"#,
        r#"DELETE FROM "undo" WHERE "person" = $1"#,
        r#"DELETE FROM "listed" WHERE "person" = $1"#,
        r#"DELETE FROM "watch" WHERE "person" = $1"#,
        r#"DELETE FROM "colour" WHERE "person" = $1"#,
        r#"DELETE FROM "preference" WHERE "person" = $1"#,
    ] {
        db::statement(statement).bind(person.to_owned()).execute()?;
    }
    Ok(())
}

pub fn drop_calendar(calendar: Id) -> Result<()> {
    let held = db::statement(r#"SELECT "body" FROM "feed" WHERE "calendar" = $1 AND "body" <> ''"#)
        .bind(calendar)
        .rows::<(String,)>()?;
    held.iter().try_for_each(|(body,)| blobs::release(body))?;
    Calendar::delete(calendar).map(drop)
}

pub fn give_calendar(calendar: Id, person: &str) -> Result<()> {
    let Some(found) = Calendar::find(calendar)? else {
        return Ok(());
    };
    let is_taken = found.is_default()
        || Calendar::query()
            .filter(Calendar::OWNER.eq(person.to_owned()))
            .filter(Calendar::NAME.eq(found.name.clone()))
            .first()?
            .is_some();
    let name = if is_taken {
        let kept: String = found.name.chars().take(200).collect();
        format!("{kept}-{calendar}")
    } else {
        found.name
    };
    db::statement(r#"UPDATE "calendar" SET "owner" = $2, "name" = $3 WHERE "id" = $1"#)
        .bind(calendar)
        .bind(person.to_owned())
        .bind(name)
        .execute()
        .map(drop)
}

pub fn due() -> Result<Vec<Due>> {
    let now = now();
    let rows = db::statement(
        r#"SELECT e."id", e."calendar", c."owner", e."uid", e."title", e."own", e."ends", e."seq", e."rings"
           FROM "event" e JOIN "calendar" c ON c."id" = e."calendar"
           WHERE e."rings" <= $1 ORDER BY e."rings" LIMIT 200"#,
    )
    .bind(now)
    .rows::<Row>()?;
    let mut found = Vec::with_capacity(rows.len().min(AT_ONCE));
    for (id, calendar, person, uid, title, own, ends, seq, since) in rows {
        let data = raw_text(id)?;
        db::statement(r#"UPDATE "event" SET "rings" = $2 WHERE "id" = $1 AND "seq" = $3"#)
            .bind(id)
            .bind(ringing::next(&data, ends, now))
            .bind(seq)
            .execute()?;
        found.push(Due {
            id,
            calendar,
            person,
            uid,
            title,
            rings: ringing::schedule(&data, since, now).ringing,
            data,
            own,
        });
    }
    Ok(found)
}

pub fn owned_by(person: &str) -> Result<Vec<Calendar>> {
    Calendar::query()
        .filter(Calendar::OWNER.eq(person.to_owned()))
        .order_by(Calendar::ID)
        .all()
}
