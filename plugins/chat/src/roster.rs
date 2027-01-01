use std::cmp::Reverse;

use acloud::prelude::*;

use crate::context::Caller;
use crate::frame::{Status, statuses};
use crate::messenger::{self as chat, Details, Member};
use crate::room::role_of;

const MOST_MEMBERS: usize = 500;
const MOST_FOUND: usize = 50;

#[data]
#[derive(Clone)]
pub struct MemberView {
    pub person: String,
    pub name: String,
    pub role: String,
    pub membership: String,
    pub status: Status,
}

pub fn members(me: &str, details: &Details) -> Result<Vec<MemberView>> {
    let mut first: Vec<&Member> = details.members.iter().collect();
    first.sort_by_cached_key(|member| {
        let turn = (member.person != me, Reverse(member.power));
        (turn, member.name.to_lowercase())
    });
    first.truncate(MOST_MEMBERS);
    viewed(first)
}

pub fn members_named(caller: &Caller, room: &str, text: &str) -> Result<Vec<MemberView>> {
    let details = chat::open(caller, room)?;
    let wanted = text.trim().trim_start_matches('@').to_lowercase();
    let mut found: Vec<&Member> = details
        .members
        .iter()
        .filter(|member| member.name.to_lowercase().contains(&wanted))
        .collect();
    found.sort_by_cached_key(|member| {
        let name = member.name.to_lowercase();
        (!name.starts_with(&wanted), name)
    });
    found.truncate(MOST_FOUND);
    viewed(found)
}

fn viewed(first: Vec<&Member>) -> Result<Vec<MemberView>> {
    let ids: Vec<String> = first.iter().map(|member| member.person.clone()).collect();
    let mut known = statuses(&ids)?;
    let mut found: Vec<MemberView> = first
        .into_iter()
        .map(|member| {
            let person = member.person.clone();
            MemberView {
                status: known.remove(&person).unwrap_or_default(),
                person,
                name: member.name.clone(),
                role: role_of(member.power).to_owned(),
                membership: member.membership.clone(),
            }
        })
        .collect();
    found.sort_by_key(|member| member.name.to_lowercase());
    Ok(found)
}
