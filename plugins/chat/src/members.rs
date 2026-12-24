use crate::messenger::{self as chat, MembershipChange, Notify, Role, Settings};
use acloud::prelude::*;

use crate::channels::{self, channel_name};
use crate::context::{Caller, shortened};
use crate::live;
use crate::shelves::named;
use crate::tables::{Bookmark, Channel, NewBookmark, Pin};

const MOST_PINS: i64 = 100;
const MOST_BOOKMARKS: i64 = 100;
const LONGEST_NAME: usize = 80;

#[data]
pub struct WantedSettings {
    pub name: Option<String>,
    pub topic: Option<String>,
    pub listed: Option<bool>,
    pub posts: Option<bool>,
    pub led: Option<bool>,
}

fn writable(caller: &Caller, room: &str) -> Result<chat::Details> {
    let details = chat::open(caller, room)?;
    if !details.can_begin {
        return Err(Error::denied());
    }
    Ok(details)
}

pub fn invite(caller: &Caller, room: &str, people: &[String], with_past: bool) -> Result<()> {
    if people.is_empty() {
        return Err(Error::invalid("problem.nobody"));
    }
    let change = if with_past {
        MembershipChange::InviteWithPast
    } else {
        MembershipChange::Invite
    };
    for person in people {
        chat::change_membership(caller, room, person, change)?;
        live::inbox_changed(person)?;
    }
    live::room_changed(room)
}

pub fn remove(caller: &Caller, room: &str, person: &str) -> Result<()> {
    chat::change_membership(caller, room, person, MembershipChange::Remove)?;
    crate::calls::shut_out(room, person)?;
    crate::alarm::heard(person, &[room.to_owned()])?;
    live::inbox_changed(person)?;
    live::room_changed(room)
}

pub fn set_role(caller: &Caller, room: &str, person: &str, role: &str) -> Result<()> {
    let role = match role {
        "admin" => Role::Admin,
        "moderator" => Role::Moderator,
        "member" => Role::Member,
        _ => return Err(Error::invalid("problem.state")),
    };
    chat::set_role(caller, room, person, role)?;
    live::room_changed(room)
}

pub fn set_notify(caller: &Caller, room: &str, notify: &str) -> Result<()> {
    let wanted = match notify {
        "everything" => Notify::Everything,
        "mentions" => Notify::Mentions,
        "nothing" => Notify::Nothing,
        _ => return Err(Error::invalid("problem.state")),
    };
    chat::set_notify(caller, room, wanted)?;
    crate::shelf::mute(caller, room, wanted == Notify::Nothing)?;
    live::inbox_changed(&caller.id)
}

pub fn change(caller: &Caller, room: &str, wanted: WantedSettings) -> Result<()> {
    if !chat::open(caller, room)?.can_manage {
        return Err(Error::denied());
    }
    let is_group = Channel::query()
        .filter(Channel::ROOM.eq(room))
        .filter(Channel::GATHERING.eq(true))
        .count()?
        > 0;
    let name = wanted.name.as_deref().map(|name| {
        if is_group {
            shortened(name, LONGEST_NAME)
        } else {
            channel_name(name)
        }
    });
    if name.as_ref().is_some_and(String::is_empty) {
        return Err(Error::invalid("problem.channelName"));
    }
    let topic = wanted.topic.map(|topic| topic.trim().to_owned());
    if name.is_some() || topic.is_some() || wanted.led.is_some() {
        chat::set_room(
            caller,
            room,
            &Settings {
                name: name.clone(),
                topic: topic.clone(),
                led: wanted.led,
                ..Settings::default()
            },
        )?;
    }
    channels::describe(caller, room, |channel| {
        if let Some(name) = name {
            channel.name = name;
        }
        if let Some(topic) = topic {
            channel.topic = topic;
        }
        channel.listed = wanted.listed.unwrap_or(channel.listed);
        channel.posts = wanted.posts.unwrap_or(channel.posts);
    })?;
    live::room_changed(room)
}

pub fn pin(caller: &Caller, room: &str, event: &str, on: bool) -> Result<()> {
    writable(caller, room)?;
    if !on {
        acloud::db::statement(r#"DELETE FROM "pin" WHERE "room" = $1 AND "event" = $2"#)
            .bind(room.to_owned())
            .bind(event.to_owned())
            .execute()?;
        return live::room_changed(room);
    }
    let found = chat::events(caller, &[event.to_owned()])?;
    if !found
        .iter()
        .any(|entry| entry.room == room && !entry.redacted)
    {
        return Err(Error::not_found());
    }
    if Pin::query().filter(Pin::ROOM.eq(room)).count()? >= MOST_PINS {
        return Err(Error::conflict("problem.tooMany"));
    }
    acloud::db::statement(
        r#"INSERT INTO "pin" ("room", "event", "person", "created_at") VALUES ($1, $2, $3, $4)
            ON CONFLICT ("room", "event") DO NOTHING"#,
    )
    .bind(room.to_owned())
    .bind(event.to_owned())
    .bind(caller.id.clone())
    .bind(Timestamp::now())
    .execute()?;
    live::room_changed(room)
}

pub fn add_bookmark(caller: &Caller, room: &str, title: &str, address: &str) -> Result<()> {
    writable(caller, room)?;
    let address = address.trim();
    let is_web = address.starts_with("https://") || address.starts_with("http://");
    if !is_web || address.len() > 2000 || address.contains(char::is_whitespace) {
        return Err(Error::invalid("problem.address"));
    }
    if Bookmark::query().filter(Bookmark::ROOM.eq(room)).count()? >= MOST_BOOKMARKS {
        return Err(Error::conflict("problem.tooMany"));
    }
    Bookmark::insert(NewBookmark {
        room: room.to_owned(),
        title: named(if title.trim().is_empty() {
            address
        } else {
            title
        })?,
        address: address.to_owned(),
    })?;
    live::room_changed(room)
}

pub fn drop_bookmark(caller: &Caller, room: &str, id: Id) -> Result<()> {
    writable(caller, room)?;
    if Bookmark::get(id)?.room != room {
        return Err(Error::not_found());
    }
    Bookmark::delete(id)?;
    live::room_changed(room)
}
