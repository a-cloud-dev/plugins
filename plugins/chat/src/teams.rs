use crate::messenger::{self as chat, MembershipChange, NewRoom};
use acloud::ErrorKind;
use acloud::prelude::*;

use crate::channels::{Register, channel_name, register};
use crate::context::{Caller, shortened};
use crate::live;
use crate::shelves::named;
use crate::tables::{Channel, NewTeam, NewTeammate, Team, Teammate};

const MOST_ADDED: usize = 100;

#[data]
#[derive(Clone)]
pub struct TeamLine {
    pub id: Id,
    pub name: String,
    pub about: String,
    pub owner: bool,
    pub shut: bool,
}

#[data]
pub struct TeammateView {
    pub person: String,
    pub name: String,
    pub owner: bool,
}

#[data]
pub struct TeamPerson {
    pub id: String,
    pub name: String,
}

#[data]
pub struct WantedTeam {
    pub name: String,
    pub about: String,
    pub general: String,
    pub people: Vec<TeamPerson>,
    pub key: String,
}

pub fn lines(me: &str) -> Result<Vec<TeamLine>> {
    let own = Teammate::query().filter(Teammate::PERSON.eq(me)).all()?;
    if own.is_empty() {
        return Ok(Vec::new());
    }
    let found = Team::query()
        .filter(Team::ID.is_in(own.iter().map(|mate| mate.team)))
        .order_by("name")
        .all()?;
    Ok(found
        .into_iter()
        .map(|team| TeamLine {
            owner: own.iter().any(|mate| mate.team == team.id && mate.owner),
            id: team.id,
            name: team.name,
            about: team.about,
            shut: team.shut,
        })
        .collect())
}

pub fn mate(caller: &Caller, team: Id) -> Result<Teammate> {
    Teammate::query()
        .filter(Teammate::TEAM.eq(team))
        .filter(Teammate::PERSON.eq(caller.id.as_str()))
        .first()?
        .ok_or_else(Error::not_found)
}

pub fn owned(caller: &Caller, team: Id) -> Result<Team> {
    if !mate(caller, team)?.owner {
        return Err(Error::denied());
    }
    Team::get(team)
}

pub fn mates(caller: &Caller, team: Id) -> Result<Vec<TeammateView>> {
    mate(caller, team)?;
    let found = Teammate::query()
        .filter(Teammate::TEAM.eq(team))
        .order_by("name")
        .all()?;
    Ok(found
        .into_iter()
        .map(|mate| TeammateView {
            person: mate.person,
            name: mate.name,
            owner: mate.owner,
        })
        .collect())
}

fn join(team: Id, person: &str, name: &str, owner: bool) -> Result<()> {
    let known = Teammate::query()
        .filter(Teammate::TEAM.eq(team))
        .filter(Teammate::PERSON.eq(person))
        .count()?;
    if known == 0 {
        Teammate::insert(NewTeammate {
            team,
            person: person.to_owned(),
            name: shortened(name, 100),
            owner,
        })?;
    }
    live::inbox_changed(person)
}

pub fn everybody(team: Id) -> Result<Vec<String>> {
    let found = Teammate::query().filter(Teammate::TEAM.eq(team)).all()?;
    Ok(found.into_iter().map(|mate| mate.person).collect())
}

pub fn create(caller: &Caller, wanted: WantedTeam) -> Result<String> {
    let name = named(&wanted.name)?;
    let general = channel_name(&wanted.general);
    if general.is_empty() {
        return Err(Error::invalid("problem.channelName"));
    }
    if wanted.people.len() > MOST_ADDED {
        return Err(Error::invalid("problem.tooMany"));
    }
    let mut people: Vec<String> = wanted.people.iter().map(|one| one.id.clone()).collect();
    people.retain(|person| *person != caller.id);
    let room = chat::create(
        caller,
        &NewRoom {
            name: general.clone(),
            people,
            direct: false,
            past: true,
            asks: false,
            sealed: false,
            key: wanted.key,
        },
    )?;
    if Channel::query()
        .filter(Channel::ROOM.eq(room.as_str()))
        .count()?
        > 0
    {
        return Ok(room);
    }
    let team = Team::insert(NewTeam {
        name,
        about: shortened(&wanted.about, 250),
        shut: false,
        created_at: Timestamp::now(),
    })?;
    join(team.id, &caller.id, &caller.name, true)?;
    for person in &wanted.people {
        join(team.id, &person.id, &person.name, false)?;
    }
    register(
        caller,
        &room,
        Register {
            name: &general,
            listed: true,
            team: Some(team.id),
            general: true,
            ..Register::default()
        },
    )?;
    Ok(room)
}

fn channels(team: Id) -> Result<Vec<Channel>> {
    Channel::query().filter(Channel::TEAM.eq(Some(team))).all()
}

fn tried(change: impl FnOnce() -> Result<()>) -> Result<bool> {
    match acloud::db::attempt(change) {
        Err(why) if why.kind() == ErrorKind::Denied => Ok(false),
        done => done.map(|()| true),
    }
}

pub fn add(caller: &Caller, team: Id, people: &[TeamPerson]) -> Result<Option<String>> {
    owned(caller, team)?;
    if people.is_empty() || people.len() > MOST_ADDED {
        return Err(Error::invalid("problem.nobody"));
    }
    for person in people {
        join(team, &person.id, &person.name, false)?;
    }
    let (mut is_missing, mut rooms) = (false, Vec::new());
    for channel in channels(team)?.into_iter().filter(|channel| channel.listed) {
        let Ok(details) = chat::open(caller, &channel.room) else {
            is_missing = true;
            continue;
        };
        let is_outside = |person: &&TeamPerson| {
            !details.members.iter().any(|member| {
                member.person == person.id
                    && matches!(member.membership.as_str(), "join" | "invite")
            })
        };
        let coming = people.iter().filter(is_outside);
        let coming: Vec<String> = coming.map(|person| person.id.clone()).collect();
        is_missing |=
            !tried(|| chat::bring(caller, &channel.room, &coming, MembershipChange::Add))?;
        rooms.push(channel.room);
    }
    chat::announce_all(&rooms, None)?;
    Ok(is_missing.then(|| "note.someChannels".to_owned()))
}

pub fn owners(team: Id) -> Result<i64> {
    Teammate::query()
        .filter(Teammate::TEAM.eq(team))
        .filter(Teammate::OWNER.eq(true))
        .count()
}

pub fn remove(caller: &Caller, team: Id, person: &str) -> Result<Option<String>> {
    let own = person == caller.id;
    if !own {
        owned(caller, team)?;
    }
    let gone = Teammate::query()
        .filter(Teammate::TEAM.eq(team))
        .filter(Teammate::PERSON.eq(person))
        .first()?
        .ok_or_else(Error::not_found)?;
    if gone.owner && owners(team)? < 2 {
        return Err(Error::conflict("problem.lastOwner"));
    }
    let (mut is_missing, mut rooms) = (false, Vec::new());
    for channel in channels(team)? {
        let Ok(details) = chat::open(caller, &channel.room) else {
            is_missing |= !own;
            continue;
        };
        let is_inside = details.members.iter().any(|member| {
            member.person == person && matches!(member.membership.as_str(), "join" | "invite")
        });
        if !is_inside {
            continue;
        }
        let is_out = tried(|| match own {
            true => chat::step_out(caller, &channel.room),
            false => chat::take_out(caller, &channel.room, person),
        })?;
        if !is_out {
            is_missing = true;
            continue;
        }
        crate::calls::shut_out(&channel.room, person)?;
        rooms.push(channel.room);
    }
    Teammate::delete(gone.id)?;
    crate::alarm::heard(person, &rooms)?;
    chat::announce_all(&rooms, None)?;
    live::inbox_changed(person)?;
    Ok(is_missing.then(|| "note.someChannels".to_owned()))
}

pub fn set_owner(caller: &Caller, team: Id, person: &str, owner: bool) -> Result<()> {
    owned(caller, team)?;
    let mate = Teammate::query()
        .filter(Teammate::TEAM.eq(team))
        .filter(Teammate::PERSON.eq(person))
        .first()?
        .ok_or_else(Error::not_found)?;
    if mate.owner && !owner && owners(team)? < 2 {
        return Err(Error::conflict("problem.lastOwner"));
    }
    Teammate { owner, ..mate }.update()?;
    live::inbox_changed(person)
}

pub fn rename(caller: &Caller, id: Id, name: &str, about: &str) -> Result<()> {
    let team = owned(caller, id)?;
    Team {
        name: named(name)?,
        about: shortened(about, 250),
        ..team
    }
    .update()?;
    live::inboxes_changed(&everybody(id)?)
}

fn rooms(team: Id) -> Result<Vec<String>> {
    Ok(channels(team)?.into_iter().map(|one| one.room).collect())
}

pub fn put_away(caller: &Caller, id: Id, shut: bool) -> Result<()> {
    let team = owned(caller, id)?;
    if team.shut == shut {
        return Ok(());
    }
    Team { shut, ..team }.update()?;
    chat::rest(caller, &rooms(id)?, shut)?;
    live::inboxes_changed(&everybody(id)?)
}

pub fn dissolve(caller: &Caller, id: Id) -> Result<()> {
    if owned(caller, id)?.shut {
        chat::rest(caller, &rooms(id)?, false)?;
    }
    let people = everybody(id)?;
    acloud::db::statement(
        r#"UPDATE "channel" SET "team" = NULL, "general" = false WHERE "team" = $1"#,
    )
    .bind(id)
    .execute()?;
    Team::delete(id)?;
    live::inboxes_changed(&people)
}
