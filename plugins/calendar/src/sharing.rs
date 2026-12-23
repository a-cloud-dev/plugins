use acloud::collections::{self, Role, Share};
use acloud::prelude::*;
use acloud::sharing::Grantee;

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
        .map_or("view", |(_, name)| name)
}

fn view(share: Share) -> ShareView {
    let (kind, party) = match share.grantee {
        Grantee::User(id) => ("user", id),
        Grantee::Group(id) => ("group", id),
        Grantee::Everyone => ("everyone", String::new()),
    };
    ShareView {
        id: share.id,
        party,
        kind: kind.to_owned(),
        name: share.name,
        role: name_of(share.role).to_owned(),
    }
}

pub fn list(calendar: &str) -> Result<Vec<ShareView>> {
    Ok(collections::shares(calendar)?
        .into_iter()
        .map(view)
        .collect())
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
        _ => return Err(Error::invalid("share with a person or a group")),
    };
    collections::grant(calendar, &grantee, role)?;
    list(calendar)
}

pub fn revoke(calendar: &str, share: &str) -> Result<Vec<ShareView>> {
    collections::revoke(calendar, share)?;
    list(calendar)
}
