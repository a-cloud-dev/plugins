use crate::messenger::{self as chat, Member};
use acloud::prelude::*;

use crate::context::Caller;
use crate::frame::{RoomLine, followed};
use crate::live;
use crate::messages::{Around, MessageView, shown};
use crate::tables::Follow;
use crate::writing::mentioned;

const MOST_SHOWN: usize = 50;

#[data]
pub struct ThreadLine {
    pub message: MessageView,
    pub room_name: String,
    pub direct: bool,
    pub fresh: i64,
}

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

pub fn lines(caller: &Caller, rooms: &[RoomLine]) -> Result<Vec<ThreadLine>> {
    let follows = followed(&caller.id, MOST_SHOWN)?;
    if follows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> = follows.iter().map(|follow| follow.event.clone()).collect();
    let entries = chat::events(&ids)?;
    let around = Around {
        me: caller.id.clone(),
        my_name: caller.name.clone(),
        ..Around::default()
    };
    let mut found: Vec<ThreadLine> = entries
        .into_iter()
        .filter(|entry| entry.replies > 0)
        .filter_map(|entry| {
            let room = rooms.iter().find(|room| room.id == entry.room)?;
            let follow = follows.iter().find(|follow| follow.event == entry.id)?;
            Some(ThreadLine {
                room_name: room.name.clone(),
                direct: !room.is_channel(),
                fresh: (i64::from(entry.replies) - follow.seen).max(0),
                message: shown(entry, &around),
            })
        })
        .collect();
    found.sort_by_key(|line| line.fresh == 0);
    Ok(found)
}
