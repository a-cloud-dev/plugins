use std::time::Duration;

use acloud::prelude::*;

use super::access;
use super::tables::Membership;
use super::types::{Mark, Notify};
use crate::context::Caller;
use crate::live;

const TYPING: Duration = Duration::from_secs(30);
const MOST_MARKS: usize = 100;

pub fn set_notify(caller: &Caller, room: &str, notify: Notify) -> Result<()> {
    let access = access::joined(caller, room)?;
    Membership {
        notify: notify.as_str().to_owned(),
        ..access.own
    }
    .update()
    .map(drop)
}

pub fn mark_read(caller: &Caller, marks: &[Mark]) -> Result<()> {
    if marks.is_empty() || marks.len() > MOST_MARKS {
        return Err(Error::invalid("problem.tooMany"));
    }
    let me = caller.id.clone();
    let mut marks: Vec<&Mark> = marks.iter().collect();
    marks.sort_by(|one, next| one.room.cmp(&next.room));
    for mark in marks {
        let known: Option<(i64,)> = acloud::db::statement(
            r#"SELECT s."position" FROM "said" s JOIN "membership" m ON m."room" = s."room"
                WHERE s."event" = $1 AND s."room" = $2 AND m."person" = $3 AND m."state" = 'join'"#,
        )
        .bind(mark.event.clone())
        .bind(mark.room.clone())
        .bind(me.clone())
        .one()?;
        let (position,) = known.ok_or_else(Error::not_found)?;
        let moved = acloud::db::statement(
            r#"UPDATE "membership" SET "read" = greatest("read", $3), "read_event" = $4
                WHERE "room" = $1 AND "person" = $2 AND ("read" < $3 OR "read_event" IS NULL)"#,
        )
        .bind(mark.room.clone())
        .bind(me.clone())
        .bind(position)
        .bind(mark.event.clone())
        .execute()?;
        if moved > 0 {
            live::room_changed(&mark.room)?;
        }
    }
    Ok(())
}

pub fn set_typing(caller: &Caller, room: &str, on: bool) -> Result<()> {
    let access = access::joined(caller, room)?;
    if !on {
        return acloud::db::statement(
            r#"DELETE FROM "typing" WHERE "room" = $1 AND "person" = $2"#,
        )
        .bind(room.to_owned())
        .bind(access.me)
        .execute()
        .map(drop);
    }
    acloud::db::statement(
        r#"INSERT INTO "typing" ("room", "person", "until") VALUES ($1, $2, $3)
            ON CONFLICT ("room", "person") DO UPDATE SET "until" = excluded."until""#,
    )
    .bind(room.to_owned())
    .bind(access.me)
    .bind(Timestamp::now().plus(TYPING))
    .execute()
    .map(drop)
}
