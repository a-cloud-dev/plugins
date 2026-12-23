use crate::messenger::{self as chat, MembershipChange, NewRoom, Settings};
use acloud::prelude::*;

use crate::context::Caller;
use crate::live;
use crate::room::WishView;
use crate::tables::{Channel, NewChannel, Wish};

const MOST_LISTED: u32 = 200;

#[data]
pub struct ListedChannel {
    pub room: String,
    pub name: String,
    pub topic: String,
    pub wished: bool,
}

#[data]
pub struct WantedRoom {
    pub name: String,
    pub topic: String,
    pub people: Vec<String>,
    pub listed: bool,
    pub key: String,
}

pub fn wishes(room: &str) -> Result<Vec<WishView>> {
    let found = Wish::query()
        .filter(Wish::ROOM.eq(room))
        .order_by("created_at")
        .all()?;
    Ok(found
        .into_iter()
        .map(|wish| WishView {
            person: wish.person,
            name: wish.name,
        })
        .collect())
}

pub fn channel_name(typed: &str) -> String {
    let lowered = typed.trim().trim_start_matches('#').to_lowercase();
    let words: Vec<&str> = lowered.split_whitespace().collect();
    words.join("-").chars().take(80).collect()
}

pub fn describe(room: &str, change: impl FnOnce(&mut Channel)) -> Result<()> {
    let found = Channel::query().filter(Channel::ROOM.eq(room)).first()?;
    if let Some(mut channel) = found {
        change(&mut channel);
        channel.changed_at = Timestamp::now();
        channel.update()?;
        return Ok(());
    }
    let details = chat::open(room)?;
    let mut channel = Channel::insert(NewChannel {
        room: room.to_owned(),
        name: details.room.name,
        topic: details.room.topic,
        listed: false,
        gathering: false,
        person: me()?.id,
        changed_at: Timestamp::now(),
    })?;
    change(&mut channel);
    channel.update().map(drop)
}

pub fn create(caller: &Caller, wanted: WantedRoom) -> Result<String> {
    let name = channel_name(&wanted.name);
    if name.is_empty() {
        return Err(Error::invalid("problem.channelName"));
    }
    let room = chat::create(&NewRoom {
        name: name.clone(),
        people: wanted.people,
        direct: false,
        key: wanted.key,
    })?;
    let topic = wanted.topic.trim().to_owned();
    if !topic.is_empty() {
        chat::set_room(
            &room,
            &Settings {
                topic: Some(topic.clone()),
                ..Settings::default()
            },
        )?;
    }
    register(caller, &room, &name, &topic, wanted.listed, false)?;
    Ok(room)
}

fn register(
    caller: &Caller,
    room: &str,
    name: &str,
    topic: &str,
    listed: bool,
    gathering: bool,
) -> Result<()> {
    acloud::db::statement(
        r#"INSERT INTO "channel" ("room", "name", "topic", "listed", "gathering", "person", "changed_at")
            VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT ("room") DO NOTHING"#,
    )
    .bind(room.to_owned())
    .bind(name.to_owned())
    .bind(topic.to_owned())
    .bind(listed)
    .bind(gathering)
    .bind(caller.id.clone())
    .bind(Timestamp::now())
    .execute()
    .map(drop)
}

pub fn talk_to(caller: &Caller, mut people: Vec<String>, key: String) -> Result<String> {
    people.retain(|person| *person != caller.id);
    people.sort();
    people.dedup();
    if people.is_empty() {
        return Err(Error::invalid("problem.nobody"));
    }
    let direct = people.len() == 1;
    let room = chat::create(&NewRoom {
        name: String::new(),
        people,
        direct,
        key,
    })?;
    if !direct {
        register(caller, &room, "", "", false, true)?;
    }
    Ok(room)
}

pub fn listed(caller: &Caller, joined: &[String], text: &str) -> Result<Vec<ListedChannel>> {
    let mut found = Channel::query()
        .filter(Channel::LISTED.eq(true))
        .order_by("name")
        .page(Page {
            offset: 0,
            limit: MOST_LISTED,
        })
        .all()?;
    let text = text.trim().to_lowercase();
    found.retain(|channel| {
        !joined.contains(&channel.room)
            && (channel.name.to_lowercase().contains(&text)
                || channel.topic.to_lowercase().contains(&text))
    });
    let asked: Vec<String> = Wish::query()
        .filter(Wish::PERSON.eq(caller.id.as_str()))
        .all()?
        .into_iter()
        .map(|wish| wish.room)
        .collect();
    Ok(found
        .into_iter()
        .map(|channel| ListedChannel {
            wished: asked.contains(&channel.room),
            room: channel.room,
            name: channel.name,
            topic: channel.topic,
        })
        .collect())
}

pub fn wish(caller: &Caller, room: &str) -> Result<()> {
    let open = Channel::query()
        .filter(Channel::ROOM.eq(room))
        .filter(Channel::LISTED.eq(true))
        .count()?;
    if open == 0 {
        return Err(Error::not_found());
    }
    acloud::db::statement(
        r#"INSERT INTO "wish" ("room", "person", "name", "created_at") VALUES ($1, $2, $3, $4)
            ON CONFLICT ("room", "person") DO NOTHING"#,
    )
    .bind(room.to_owned())
    .bind(caller.id.clone())
    .bind(caller.name.clone())
    .bind(Timestamp::now())
    .execute()?;
    live::room_changed(room)
}

pub fn answer_wish(room: &str, person: &str, welcome: bool) -> Result<()> {
    let details = chat::open(room)?;
    if !details.can_invite {
        return Err(Error::denied());
    }
    let wish = Wish::query()
        .filter(Wish::ROOM.eq(room))
        .filter(Wish::PERSON.eq(person))
        .first()?
        .ok_or_else(Error::not_found)?;
    if welcome {
        chat::change_membership(room, person, MembershipChange::Invite)?;
    }
    Wish::delete(wish.id)?;
    live::inbox_changed(person)?;
    live::room_changed(room)
}
