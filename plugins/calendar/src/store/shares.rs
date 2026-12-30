use acloud::ErrorKind;
use acloud::directory;
use acloud::prelude::*;
use acloud::sharing::{self, Grantee};

use super::Access;
use super::fault::{Fault, Outcome};
use super::listed;
use super::orphans;
use super::roles::Role;
use super::searching;

pub struct Share {
    pub id: i64,
    pub grantee: Grantee,
    pub name: String,
    pub role: Role,
}

const NOT_YOURS: Fault = Fault::Denied("Only the owner gives the right to manage");

fn names(grantees: &[Grantee]) -> Result<Vec<(Grantee, String)>> {
    let parties = directory::lookup(grantees)?;
    Ok(parties
        .into_iter()
        .map(|party| (party.grantee(), party.name))
        .collect())
}

pub fn shares(access: &Access) -> Outcome<Vec<Share>> {
    if !access.role.can_manage() {
        return Err(Fault::Denied("Only who manages a calendar sees its shares"));
    }
    let held = access.calendar.resource().shares()?;
    let grantees: Vec<Grantee> = held.iter().map(|share| share.grantee.clone()).collect();
    let names = names(&grantees)?;
    Ok(held
        .into_iter()
        .filter_map(|share| {
            let known = names.iter().find(|(grantee, _)| *grantee == share.grantee);
            Some(Share {
                id: share.id,
                name: known.map(|(_, name)| name.clone()).unwrap_or_default(),
                role: Role::of(&share.actions)?,
                grantee: share.grantee,
            })
        })
        .collect())
}

fn may_change(access: &Access, role: Role) -> Outcome<()> {
    if access.role == Role::Owner || role < Role::Manage {
        return Ok(());
    }
    Err(NOT_YOURS)
}

pub fn grant(access: &Access, grantee: &Grantee, role: Role) -> Outcome<()> {
    let held = shares(access)?;
    if role == Role::Owner {
        return Err(Fault::Denied("A calendar has one owner"));
    }
    let is_everyone = *grantee == Grantee::Everyone;
    if is_everyone && role == Role::Manage {
        return Err(Fault::Denied(
            "Only people and groups can manage a calendar",
        ));
    }
    may_change(access, role)?;
    if let Some(current) = held.iter().find(|share| share.grantee == *grantee) {
        may_change(access, current.role)?;
    }
    if matches!(grantee, Grantee::User(id) if *id == access.calendar.owner) {
        let reason = "the owner already has access";
        return Err(Fault::Invalid(reason.to_owned()));
    }
    if !is_everyone && names(std::slice::from_ref(grantee))?.is_empty() {
        return Err(Fault::Invalid("nobody has this name".to_owned()));
    }
    if is_everyone {
        listed::open_to_all(&access.calendar)?;
    }
    if let Grantee::User(id) = grantee
        && access.calendar.offered
    {
        listed::add(&access.calendar, std::slice::from_ref(id))?;
    }
    let resource = access.calendar.resource();
    resource.share(grantee, role.actions())?;
    searching::mirror(access.calendar.id, grantee, Some(role))?;
    orphans::welcomed(access.calendar.id, grantee, role.can_manage())?;
    Ok(())
}

pub fn revoke(access: &Access, share: i64) -> Outcome<()> {
    let me = me()?.id;
    let held = shares(access)?;
    let found = held.iter().find(|held| held.id == share);
    let found = found.ok_or(Fault::NotFound)?;
    if !matches!(&found.grantee, Grantee::User(id) if *id == me) {
        may_change(access, found.role)?;
    }
    searching::mirror(access.calendar.id, &found.grantee, None)?;
    sharing::revoke(share)?;
    if found.grantee == Grantee::Everyone {
        listed::close_to_all(&access.calendar)?;
    }
    settled_later(access.calendar.id, &found.grantee)?;
    Ok(())
}

pub fn leave(access: &Access) -> Outcome<()> {
    let through_others = Fault::Denied("This calendar is shared with a group, not with you alone");
    if access.role == Role::Owner {
        return Err(Fault::Denied("The owner cannot leave a calendar"));
    }
    if access.calendar.offered {
        return Ok(listed::drop_mine(&access.calendar)?);
    }
    let myself = Grantee::User(me()?.id);
    withdraw(access, &myself, through_others)?;
    searching::unmirror_own(access.calendar.id, &myself)?;
    Ok(settled_later(access.calendar.id, &myself)?)
}

fn settled_later(calendar: Id, grantee: &Grantee) -> acloud::Result<()> {
    match orphans::left(calendar, grantee)? {
        true => crate::orphaned::queue(calendar),
        false => Ok(()),
    }
}

fn withdraw(access: &Access, myself: &Grantee, through_others: Fault) -> Outcome<()> {
    if access.role.can_manage() {
        let held = shares(access)?;
        let own = held.iter().find(|share| share.grantee == *myself);
        sharing::revoke(own.ok_or(through_others)?.id)?;
        return Ok(());
    }
    let resource = access.calendar.resource();
    match resource.share(myself, Role::Busy.actions()) {
        Ok(own) => Ok(sharing::revoke(own.id)?),
        Err(error) if error.kind() == ErrorKind::Denied => Err(through_others),
        Err(error) => Err(error.into()),
    }
}
