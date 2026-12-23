use crate::messenger::{self as chat, Member};
use acloud::prelude::*;

use crate::context::Caller;
use crate::live;
use crate::tables::Follow;
use crate::writing::mentioned;

fn follow(person: &str, room: &str, event: &str) -> Result<()> {
    acloud::db::statement(
        r#"INSERT INTO "follow" ("person", "room", "event", "following", "seen", "touched_at")
            VALUES ($1, $2, $3, true, 0, $4) ON CONFLICT ("person", "event") DO NOTHING"#,
    )
    .bind(person.to_owned())
    .bind(room.to_owned())
    .bind(event.to_owned())
    .bind(Timestamp::now())
    .execute()
    .map(drop)
}

pub fn begun(room: &str, event: &str, text: &str, members: &[Member]) -> Result<()> {
    if ["@channel", "@here", "@everyone"]
        .iter()
        .any(|word| text.contains(word))
    {
        return Ok(());
    }
    for member in mentioned(text, members) {
        if let Some(person) = &member.person {
            follow(person, room, event)?;
        }
    }
    Ok(())
}

pub fn answered(
    caller: &Caller,
    room: &str,
    root: &str,
    text: &str,
    members: &[Member],
) -> Result<()> {
    let first = chat::events(&[root.to_owned()])?;
    let entry = first
        .into_iter()
        .find(|entry| entry.room == room)
        .ok_or_else(Error::not_found)?;
    follow(&caller.id, room, root)?;
    if let Some(author) = &entry.person {
        follow(author, room, root)?;
    }
    begun(room, root, text, members)?;
    acloud::db::statement(
        r#"UPDATE "follow" SET "touched_at" = $2, "seen" = CASE WHEN "person" = $3 THEN $4 ELSE "seen" END
            WHERE "event" = $1"#,
    )
    .bind(root.to_owned())
    .bind(Timestamp::now())
    .bind(caller.id.clone())
    .bind(i64::from(entry.replies))
    .execute()
    .map(drop)
}

pub fn set_following(caller: &Caller, room: &str, root: &str, on: bool) -> Result<()> {
    let found = chat::events(&[root.to_owned()])?;
    if !found.iter().any(|entry| entry.room == room) {
        return Err(Error::not_found());
    }
    follow(&caller.id, room, root)?;
    acloud::db::statement(
        r#"UPDATE "follow" SET "following" = $3 WHERE "person" = $1 AND "event" = $2"#,
    )
    .bind(caller.id.clone())
    .bind(root.to_owned())
    .bind(on)
    .execute()?;
    live::inbox_changed(&caller.id)
}

pub fn followers(root: &str) -> Result<Vec<String>> {
    let found = Follow::query()
        .filter(Follow::EVENT.eq(root))
        .filter(Follow::FOLLOWING.eq(true))
        .all()?;
    Ok(found.into_iter().map(|follow| follow.person).collect())
}

pub fn seen(me: &str, root: &str, replies: i64) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "follow" SET "seen" = $3 WHERE "person" = $1 AND "event" = $2 AND "seen" < $3"#,
    )
    .bind(me.to_owned())
    .bind(root.to_owned())
    .bind(replies)
    .execute()
    .map(drop)
}
