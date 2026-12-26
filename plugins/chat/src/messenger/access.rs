use acloud::prelude::*;

use super::tables::{Conversation, Membership};
use crate::context::Caller;

pub const MANAGES: i32 = 50;
pub const OWNS: i32 = 100;

pub struct Access {
    pub me: String,
    pub talk: Conversation,
    pub own: Membership,
}

pub fn membership(room: &str, person: &str) -> Result<Option<Membership>> {
    Membership::query()
        .filter(Membership::ROOM.eq(room))
        .filter(Membership::PERSON.eq(person))
        .first()
}

pub fn talk(room: &str) -> Result<Conversation> {
    Conversation::query()
        .filter(Conversation::ROOM.eq(room))
        .first()?
        .ok_or_else(Error::not_found)
}

pub fn known(caller: &Caller, room: &str) -> Result<Access> {
    let own = membership(room, &caller.id)?
        .filter(|own| matches!(own.state.as_str(), "join" | "invite"))
        .ok_or_else(Error::not_found)?;
    let talk = talk(room)?;
    Ok(Access {
        me: caller.id.clone(),
        talk,
        own,
    })
}

pub fn joined(caller: &Caller, room: &str) -> Result<Access> {
    let access = known(caller, room)?;
    if access.own.state != "join" {
        return Err(Error::not_found());
    }
    Ok(access)
}

pub fn changing(caller: &Caller, room: &str) -> Result<Access> {
    let access = joined(caller, room)?;
    if access.talk.shut {
        return Err(Error::conflict("problem.shut"));
    }
    Ok(access)
}

pub fn writing(caller: &Caller, room: &str) -> Result<Access> {
    let access = changing(caller, room)?;
    if access.talk.encrypted {
        return Err(Error::conflict("problem.state"));
    }
    Ok(access)
}

pub fn key(key: &str) -> Result<()> {
    if key.is_empty() || key.len() > 64 {
        return Err(Error::invalid("problem.key"));
    }
    Ok(())
}

pub fn seated(caller: &Caller, room: &str) -> Result<()> {
    joined(caller, room).map(drop)
}
