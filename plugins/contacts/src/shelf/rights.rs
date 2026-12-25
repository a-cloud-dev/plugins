use std::collections::BTreeMap;

use acloud::directory;
use acloud::live;
use acloud::prelude::*;
use acloud::sharing;

use super::Shelf;
use crate::tables::AddressBook;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Right {
    Unknown,
    View,
    Edit,
    Manage,
    Owner,
}

pub enum Party {
    User(String),
    Group(String),
    Everyone,
    Unknown,
}

pub struct Share {
    pub id: String,
    pub party: Party,
    pub name: String,
    pub right: Right,
}

fn right_of(actions: &[String]) -> Right {
    let may = |action: &str| actions.iter().any(|held| held == action);
    match (may("view"), may("edit"), may("share")) {
        (true, true, true) => Right::Manage,
        (true, true, false) => Right::Edit,
        (true, false, _) => Right::View,
        _ => Right::Unknown,
    }
}

fn actions_of(right: Right) -> Result<&'static [&'static str]> {
    match right {
        Right::View => Ok(&["view"]),
        Right::Edit => Ok(&["view", "edit"]),
        Right::Manage => Ok(&["view", "edit", "share"]),
        _ => Err(Error::invalid("the right is view, edit or manage")),
    }
}

pub(super) fn held() -> Result<BTreeMap<Id, Right>> {
    let all = sharing::accessible(<AddressBook as Table>::NAME, "view")?.into_iter();
    let known = all.filter_map(|held| Some((held.id.parse().ok()?, right_of(&held.actions))));
    Ok(known.collect())
}

fn named(grantee: &Grantee, known: &[directory::Party]) -> String {
    let party = known.iter().find(|party| party.grantee() == *grantee);
    party.map(|party| party.name.clone()).unwrap_or_default()
}

pub fn shares(shelf: &Shelf) -> Result<Vec<Share>> {
    shelf.require(Right::Manage)?;
    let given = AddressBook::item(shelf.key).shares()?;
    let parties: Vec<Grantee> = given.iter().map(|share| share.grantee.clone()).collect();
    let known = directory::lookup(&parties)?;
    let shown = given.into_iter().map(|share| Share {
        id: share.id.to_string(),
        name: named(&share.grantee, &known),
        right: right_of(&share.actions),
        party: match share.grantee {
            Grantee::User(id) => Party::User(id),
            Grantee::Group(id) => Party::Group(id),
            Grantee::Everyone => Party::Everyone,
            _ => Party::Unknown,
        },
    });
    Ok(shown.collect())
}

fn same(a: &Party, b: &Party) -> bool {
    match (a, b) {
        (Party::User(a), Party::User(b)) | (Party::Group(a), Party::Group(b)) => a == b,
        (Party::Everyone, Party::Everyone) => true,
        _ => false,
    }
}

fn may_change(shelf: &Shelf, right: Right) -> Result<()> {
    shelf.require(if right >= Right::Manage {
        Right::Owner
    } else {
        Right::Manage
    })
}

pub fn grant(shelf: &Shelf, party: &Party, right: Right) -> Result<()> {
    let grantee = match party {
        Party::User(id) if *id == shelf.owner => {
            return Err(Error::invalid("the owner already has every right"));
        }
        Party::User(id) => Grantee::User(id.clone()),
        Party::Group(id) => Grantee::Group(id.clone()),
        Party::Everyone => Grantee::Everyone,
        Party::Unknown => return Err(Error::invalid("share with a person or a group")),
    };
    may_change(shelf, right)?;
    let given = shares(shelf)?;
    if let Some(before) = given.iter().find(|share| same(&share.party, party)) {
        may_change(shelf, before.right)?;
    }
    let item = AddressBook::item(shelf.key);
    item.share(&grantee, actions_of(right)?)?;
    live::changed(shelf.subject())
}

pub fn revoke(shelf: &Shelf, share: &str) -> Result<()> {
    let given = shares(shelf)?;
    let found = given.iter().find(|held| held.id == share);
    may_change(shelf, found.ok_or_else(Error::not_found)?.right)?;
    sharing::revoke(share.parse().map_err(|_| Error::not_found())?)?;
    live::changed(shelf.subject())
}

pub fn leave(shelf: &Shelf) -> Result<()> {
    if shelf.right == Right::Owner {
        return Err(Error::denied());
    }
    let mine = Grantee::User(me()?.id);
    let share = AddressBook::item(shelf.key).share(&mine, &["view"])?;
    sharing::revoke(share.id)?;
    live::changed(shelf.subject())
}
