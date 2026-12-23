use std::collections::BTreeMap;

use acloud::collections::{self, Batch, Collection, Details, Key, Kind, Object, Role};
use acloud::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Right {
    Unknown,
    Busy,
    View,
    Edit,
    Manage,
    Owner,
}

#[derive(Clone)]
pub struct Shelf {
    pub id: String,
    pub name: String,
    pub description: String,
    pub colour: String,
    pub right: Right,
    pub owner: String,
    pub owner_name: String,
    pub is_default: bool,
    pub token: String,
    timezone: String,
}

pub struct Face {
    pub name: String,
    pub description: String,
    pub colour: String,
}

pub struct Entry {
    pub uid: String,
    pub etag: String,
    pub data: String,
}

pub struct News {
    pub changed: Vec<Entry>,
    pub removed: Vec<String>,
    pub token: String,
    pub more: bool,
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

pub struct Version {
    pub shelf: String,
    pub uid: String,
    pub etag: String,
}

enum Change {
    Add(String, String, String),
    Replace(Version, String),
    Remove(Version),
    Move(Version, String),
}

const MOST_BYTES: usize = 700 * 1024;

#[derive(Default)]
pub struct Changes(Vec<Change>);

pub type Written = BTreeMap<(String, String), Option<String>>;

fn right_of(role: Role) -> Right {
    match role {
        Role::Busy => Right::Busy,
        Role::View => Right::View,
        Role::Edit => Right::Edit,
        Role::Manage => Right::Manage,
        Role::Owner => Right::Owner,
        _ => Right::Unknown,
    }
}

fn role_of(right: Right) -> Result<Role> {
    match right {
        Right::View => Ok(Role::View),
        Right::Edit => Ok(Role::Edit),
        Right::Manage => Ok(Role::Manage),
        _ => Err(Error::invalid("the right is view, edit or manage")),
    }
}

impl From<Collection> for Shelf {
    fn from(held: Collection) -> Self {
        Self {
            id: held.id,
            name: held.name,
            description: held.description,
            colour: held.color,
            right: right_of(held.role),
            owner: held.owner,
            owner_name: held.owner_name,
            is_default: held.is_default,
            token: held.token,
            timezone: held.timezone,
        }
    }
}

impl Face {
    fn details(self, timezone: &str) -> Details {
        Details {
            name: self.name,
            description: self.description,
            color: self.colour,
            timezone: timezone.to_owned(),
        }
    }
}

pub fn readable() -> Result<Vec<Shelf>> {
    let all = collections::all(Kind::AddressBook)?.into_iter();
    let shelves = all.map(Shelf::from);
    Ok(shelves.filter(|held| held.right >= Right::View).collect())
}

pub fn create(face: Face) -> Result<String> {
    Ok(collections::create(Kind::AddressBook, &face.details(""))?.id)
}

pub fn update(shelf: &Shelf, face: Face) -> Result<()> {
    collections::update(&shelf.id, &face.details(&shelf.timezone)).map(drop)
}

pub fn delete(id: &str) -> Result<()> {
    collections::delete(id)
}

pub fn leave(id: &str) -> Result<()> {
    collections::leave(id)
}

pub fn news(id: &str, token: Option<&str>, limit: u32) -> Result<News> {
    let delta = collections::changes(id, token, limit)?;
    let changed = delta.changed.into_iter().map(|object| Entry {
        uid: object.key.uid,
        etag: object.etag,
        data: object.data,
    });
    Ok(News {
        changed: changed.collect(),
        removed: delta.removed,
        token: delta.token,
        more: delta.more,
    })
}

pub fn shares(id: &str) -> Result<Vec<Share>> {
    let rows = collections::shares(id)?.into_iter();
    let shown = rows.map(|share| Share {
        id: share.id,
        party: match share.grantee {
            Grantee::User(id) => Party::User(id),
            Grantee::Group(id) => Party::Group(id),
            Grantee::Everyone => Party::Everyone,
            _ => Party::Unknown,
        },
        name: share.name,
        right: right_of(share.role),
    });
    Ok(shown.collect())
}

pub fn grant(id: &str, party: &Party, right: Right) -> Result<()> {
    let grantee = match party {
        Party::User(id) => Grantee::User(id.clone()),
        Party::Group(id) => Grantee::Group(id.clone()),
        Party::Everyone => Grantee::Everyone,
        Party::Unknown => return Err(Error::invalid("share with a person or a group")),
    };
    collections::grant(id, &grantee, role_of(right)?).map(drop)
}

pub fn revoke(id: &str, share: &str) -> Result<()> {
    collections::revoke(id, share)
}

impl Version {
    fn key(&self) -> Key {
        Key::new(&self.shelf, &self.uid)
    }
}

impl Change {
    fn size(&self) -> usize {
        match self {
            Self::Add(_, _, data) | Self::Replace(_, data) => data.len(),
            Self::Remove(_) | Self::Move(..) => 0,
        }
    }

    fn version(&self) -> Option<&Version> {
        match self {
            Self::Add(..) => None,
            Self::Replace(version, _) | Self::Remove(version) | Self::Move(version, _) => {
                Some(version)
            }
        }
    }
}

fn read(versions: &[&Version]) -> Result<BTreeMap<Key, Object>> {
    let mut found = BTreeMap::new();
    let mut left: Vec<Key> = versions.iter().map(|version| version.key()).collect();
    while !left.is_empty() {
        let fetched = collections::get(&left)?;
        if fetched.items.is_empty() {
            break;
        }
        let items = fetched.items.into_iter();
        found.extend(items.map(|object| (object.key.clone(), object)));
        left = fetched.rest;
    }
    for version in versions {
        let is_same = |object: &Object| object.etag == version.etag;
        if !found.get(&version.key()).is_some_and(is_same) {
            return Err(Error::conflict("somebody else changed this contact"));
        }
    }
    Ok(found)
}

impl Changes {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn add(&mut self, shelf: &str, uid: &str, data: String) {
        let change = Change::Add(shelf.to_owned(), uid.to_owned(), data);
        self.0.push(change);
    }

    pub fn replace(&mut self, version: Version, data: String) {
        self.0.push(Change::Replace(version, data));
    }

    pub fn remove(&mut self, version: Version) {
        self.0.push(Change::Remove(version));
    }

    pub fn relocate(&mut self, version: Version, to: &str) {
        self.0.push(Change::Move(version, to.to_owned()));
    }

    pub fn apply(self) -> Result<Written> {
        let mut written = Written::new();
        let (mut portion, mut bytes) = (Vec::new(), 0);
        for change in self.0 {
            let size = change.size();
            if bytes + size > MOST_BYTES && !portion.is_empty() {
                written.extend(write(&std::mem::take(&mut portion))?);
                bytes = 0;
            }
            bytes += size;
            portion.push(change);
        }
        written.extend(write(&portion)?);
        Ok(written)
    }
}

fn write(changes: &[Change]) -> Result<Written> {
    let versions: Vec<&Version> = changes.iter().filter_map(Change::version).collect();
    let held = read(&versions)?;
    let object = |version: &Version| held.get(&version.key()).ok_or_else(Error::not_found);
    let mut batch = Batch::new();
    let mut written = Written::new();
    for change in changes {
        batch = match change {
            Change::Add(shelf, uid, data) => batch.add(shelf, uid, data.as_str()),
            Change::Replace(version, data) => batch.replace(object(version)?, data.as_str()),
            Change::Remove(version) => batch.remove(object(version)?),
            Change::Move(version, to) => {
                written.insert((version.shelf.clone(), version.uid.clone()), None);
                batch.move_to(object(version)?, to)
            }
        };
    }
    let applied = batch.apply()?.items.into_iter();
    written.extend(applied.map(|one| ((one.key.collection, one.key.uid), one.etag)));
    Ok(written)
}
