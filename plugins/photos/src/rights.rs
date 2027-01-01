use acloud::directory::{self, PartyKind};
use acloud::prelude::*;
use acloud::sharing;

use crate::tables::Album;

const MOST_FOUND: u32 = 20;

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    View,
    Edit,
}

#[data]
pub struct Party {
    pub id: String,
    pub name: String,
    pub group: bool,
}

#[data]
pub struct Shared {
    pub id: i64,
    pub party: String,
    pub name: String,
    pub group: bool,
    pub role: Role,
}

impl Role {
    fn actions(self) -> &'static [&'static str] {
        match self {
            Self::View => &["view"],
            Self::Edit => &["view", "edit"],
        }
    }

    pub fn of(actions: &[String]) -> Option<Self> {
        let may = |action: &str| actions.iter().any(|held| held == action);
        match (may("view"), may("edit")) {
            (true, true) => Some(Self::Edit),
            (true, false) => Some(Self::View),
            _ => None,
        }
    }
}

pub fn require(album: i64, action: &str) -> Result<()> {
    let actions = Album::item(Id::from(album)).my_actions()?;
    if actions.is_empty() {
        return Err(Error::not_found());
    }
    if actions.iter().any(|held| held == action) {
        Ok(())
    } else {
        Err(Error::denied())
    }
}

fn key(grantee: &Grantee) -> String {
    match grantee {
        Grantee::User(id) => format!("user:{id}"),
        Grantee::Group(id) => format!("group:{id}"),
        _ => "everyone:".to_owned(),
    }
}

fn grantee(party: &str) -> Result<Grantee> {
    match party.split_once(':') {
        Some(("user", id)) if !id.is_empty() => Ok(Grantee::User(id.to_owned())),
        Some(("group", id)) if !id.is_empty() => Ok(Grantee::Group(id.to_owned())),
        Some(("everyone", "")) => Ok(Grantee::Everyone),
        _ => Err(Error::invalid("share with a person or a group")),
    }
}

pub fn find(text: &str) -> Result<Vec<Party>> {
    let found = directory::find(text, MOST_FOUND)?.into_iter();
    Ok(found
        .map(|party| Party {
            id: key(&party.grantee()),
            group: matches!(party.kind, PartyKind::Group),
            name: party.name,
        })
        .collect())
}

pub fn shares(album: i64) -> Result<Vec<Shared>> {
    require(album, "share")?;
    let given = Album::item(Id::from(album)).shares()?;
    let parties: Vec<Grantee> = given.iter().map(|share| share.grantee.clone()).collect();
    let known = directory::lookup(&parties)?;
    let shown = given.into_iter().filter_map(|share| {
        let party = known.iter().find(|party| party.grantee() == share.grantee);
        Some(Shared {
            id: share.id,
            party: key(&share.grantee),
            name: party.map(|party| party.name.clone()).unwrap_or_default(),
            group: !matches!(share.grantee, Grantee::User(_)),
            role: Role::of(&share.actions)?,
        })
    });
    Ok(shown.collect())
}

pub fn give(album: i64, party: &str, role: Role) -> Result<()> {
    require(album, "share")?;
    let grantee = grantee(party)?;
    if grantee == Grantee::User(me()?.id) {
        return Err(Error::invalid("the album is yours already"));
    }
    Album::item(Id::from(album)).share(&grantee, role.actions())?;
    Ok(())
}

pub fn take(album: i64, share: i64) -> Result<()> {
    let is_here = shares(album)?.iter().any(|held| held.id == share);
    if !is_here {
        return Err(Error::not_found());
    }
    sharing::revoke(share)
}

pub fn leave(album: i64) -> Result<()> {
    require(album, "view")?;
    let item = Album::item(Id::from(album));
    if item.can("share")? {
        return Err(Error::denied());
    }
    let share = item.share(&Grantee::User(me()?.id), &["view"])?;
    sharing::revoke(share.id)
}
