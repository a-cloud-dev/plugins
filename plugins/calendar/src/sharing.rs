use acloud::prelude::*;
use acloud::sharing::Grantee;
use acloud::{Subject, live};

use crate::provider::{self, Role, Share};

#[acloud::data]
pub struct ShareView {
    pub id: String,
    pub party: String,
    pub kind: String,
    pub name: String,
    pub role: String,
}

#[acloud::data]
pub struct Wanted {
    pub id: String,
    pub kind: String,
    pub role: String,
}

const ROLES: [(Role, &str); 4] = [
    (Role::Busy, "busy"),
    (Role::View, "view"),
    (Role::Edit, "edit"),
    (Role::Manage, "manage"),
];

fn name_of(role: Role) -> &'static str {
    ROLES
        .iter()
        .find(|(known, _)| *known == role)
        .map_or("other", |(_, name)| name)
}

fn view(share: Share) -> ShareView {
    let (kind, party) = match share.grantee {
        Grantee::User(id) => ("user", id),
        Grantee::Group(id) => ("group", id),
        Grantee::Everyone => ("everyone", String::new()),
        _ => ("other", String::new()),
    };
    ShareView {
        id: share.id,
        party,
        kind: kind.to_owned(),
        name: share.name,
        role: name_of(share.role).to_owned(),
    }
}

const GROUPS: &str = "groups";

pub fn lists_of(person: &str) -> [Subject; 2] {
    [person, GROUPS].map(|id| Subject::new("calendars", id))
}

pub fn tell(share: &ShareView) -> Result<()> {
    let id = if share.kind == "user" {
        share.party.as_str()
    } else {
        GROUPS
    };
    live::changed(Subject::new("calendars", id))
}

pub fn list(calendar: &str) -> Result<Vec<ShareView>> {
    Ok(provider::shares(calendar)?.into_iter().map(view).collect())
}

pub fn grant(calendar: &str, wanted: &Wanted) -> Result<Vec<ShareView>> {
    let role = ROLES
        .iter()
        .find(|(_, name)| *name == wanted.role)
        .map(|(role, _)| *role)
        .ok_or_else(|| Error::invalid("unknown role"))?;
    let grantee = match wanted.kind.as_str() {
        "user" => Grantee::User(wanted.id.clone()),
        "group" => Grantee::Group(wanted.id.clone()),
        "everyone" if wanted.id.is_empty() => Grantee::Everyone,
        _ => return Err(Error::invalid("share with a person, a group or everyone")),
    };
    provider::grant(calendar, &grantee, role)?;
    let shares = list(calendar)?;
    shares
        .iter()
        .filter(|share| share.kind == wanted.kind && share.party == wanted.id)
        .try_for_each(tell)?;
    Ok(shares)
}

pub fn revoke(calendar: &str, share: &str) -> Result<Vec<ShareView>> {
    let before = list(calendar)?;
    provider::revoke(calendar, share)?;
    before
        .iter()
        .filter(|held| held.id == share)
        .try_for_each(tell)?;
    list(calendar)
}
