use crate::messenger::{self as chat, MembershipChange, NewRoom, Settings};
use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::live;
use crate::members::LONGEST_NAME;
use crate::room::WishView;
use crate::sealing;
use crate::tables::{Channel, NewChannel, Team, Wish};
use crate::teams;

const MOST_LISTED: u32 = 200;

#[data]
pub struct ListedChannel {
    pub room: String,
    pub name: String,
    pub topic: String,
    pub team: Option<Id>,
}

#[data]
pub struct WantedRoom {
    pub name: String,
    pub topic: String,
    pub people: Vec<String>,
    pub listed: bool,
    pub team: Option<Id>,
    pub key: String,
}

#[derive(Default)]
pub struct Register<'a> {
    pub name: &'a str,
    pub topic: &'a str,
    pub listed: bool,
    pub gathering: bool,
    pub team: Option<Id>,
    pub general: bool,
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

pub fn describe(caller: &Caller, room: &str, change: impl FnOnce(&mut Channel)) -> Result<()> {
    let found = Channel::query().filter(Channel::ROOM.eq(room)).first()?;
    if let Some(mut channel) = found {
        change(&mut channel);
        channel.changed_at = Timestamp::now();
        channel.update()?;
        return Ok(());
    }
    let details = chat::open(caller, room)?;
    let mut channel = Channel::insert(NewChannel {
        room: room.to_owned(),
        name: details.room.name,
        topic: details.room.topic,
        listed: false,
        gathering: false,
        team: None,
        general: false,
        posts: false,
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
    let mut people = wanted.people;
    if let Some(team) = wanted.team {
        teams::mate(caller, team)?;
        if Team::get(team)?.shut {
            return Err(Error::conflict("problem.shut"));
        }
        if wanted.listed {
            people.extend(teams::everybody(team)?);
        }
    }
    people.retain(|person| *person != caller.id);
    people.sort();
    people.dedup();
    let told = people.clone();
    let room = chat::create(
        caller,
        &NewRoom {
            name: name.clone(),
            people,
            direct: false,
            past: true,
            asks: false,
            sealed: false,
            key: wanted.key,
        },
    )?;
    let topic = wanted.topic.trim().to_owned();
    if !topic.is_empty() {
        chat::set_room(
            caller,
            &room,
            &Settings {
                topic: Some(topic.clone()),
                ..Settings::default()
            },
        )?;
    }
    register(
        caller,
        &room,
        Register {
            name: &name,
            topic: &topic,
            listed: wanted.listed,
            team: wanted.team,
            ..Register::default()
        },
    )?;
    live::inboxes_changed(&told)?;
    Ok(room)
}

pub fn register(caller: &Caller, room: &str, wanted: Register<'_>) -> Result<()> {
    acloud::db::statement(
        r#"INSERT INTO "channel" ("room", "name", "topic", "listed", "gathering", "person", "changed_at", "team", "general", "posts")
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) ON CONFLICT ("room") DO NOTHING"#,
    )
    .bind(room.to_owned())
    .bind(wanted.name.to_owned())
    .bind(wanted.topic.to_owned())
    .bind(wanted.listed)
    .bind(wanted.gathering)
    .bind(caller.id.clone())
    .bind(Timestamp::now())
    .bind(wanted.team)
    .bind(wanted.general)
    .bind(wanted.team.is_some())
    .execute()
    .map(drop)
}

#[derive(Default)]
pub struct Talking {
    pub people: Vec<String>,
    pub name: String,
    pub asks: bool,
    pub sealed: bool,
    pub key: String,
}

pub fn talk_to(caller: &Caller, wanted: Talking) -> Result<String> {
    let mut people = wanted.people;
    if people.is_empty() {
        return Err(Error::invalid("problem.nobody"));
    }
    if wanted.sealed && !sealing::HAS_LIBRARY {
        return Err(Error::invalid("problem.sealedAway"));
    }
    if wanted.sealed && sealing::permitted()?.is_none() {
        return Err(Error::denied());
    }
    people.retain(|person| *person != caller.id);
    people.sort();
    people.dedup();
    if people.is_empty() {
        people.push(caller.id.clone());
    }
    let direct = people.len() == 1;
    let name = if direct {
        String::new()
    } else {
        shortened(&wanted.name, LONGEST_NAME)
    };
    let room = chat::create(
        caller,
        &NewRoom {
            name: name.clone(),
            people,
            direct,
            past: false,
            asks: wanted.asks,
            sealed: wanted.sealed,
            key: wanted.key,
        },
    )?;
    if !direct {
        let group = Register {
            name: &name,
            gathering: true,
            ..Register::default()
        };
        register(caller, &room, group)?;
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
    let own: Vec<Id> = teams::lines(&caller.id)?
        .into_iter()
        .map(|team| team.id)
        .collect();
    let text = text.trim().to_lowercase();
    found.retain(|channel| {
        !joined.contains(&channel.room)
            && channel.team.is_none_or(|team| own.contains(&team))
            && (channel.name.to_lowercase().contains(&text)
                || channel.topic.to_lowercase().contains(&text))
    });
    Ok(found
        .into_iter()
        .map(|channel| ListedChannel {
            room: channel.room,
            name: channel.name,
            topic: channel.topic,
            team: channel.team,
        })
        .collect())
}

pub fn join(caller: &Caller, room: &str) -> Result<()> {
    if chat::is_known(caller, room)? {
        return chat::join(caller, room);
    }
    let open = Channel::query()
        .filter(Channel::ROOM.eq(room))
        .filter(Channel::LISTED.eq(true))
        .first()?
        .ok_or_else(Error::not_found)?;
    if let Some(team) = open.team {
        teams::mate(caller, team)?;
    }
    chat::walk_in(caller, room)
}

pub fn answer_wish(caller: &Caller, room: &str, person: &str, welcome: bool) -> Result<()> {
    let details = chat::open(caller, room)?;
    if !details.can_invite {
        return Err(Error::denied());
    }
    let wish = Wish::query()
        .filter(Wish::ROOM.eq(room))
        .filter(Wish::PERSON.eq(person))
        .first()?
        .ok_or_else(Error::not_found)?;
    if welcome {
        chat::change_membership(caller, room, person, MembershipChange::Add)?;
    }
    Wish::delete(wish.id)?;
    live::inbox_changed(person)?;
    live::room_changed(room)
}
