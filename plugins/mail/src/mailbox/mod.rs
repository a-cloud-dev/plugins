mod delivery;
mod read;
mod types;
mod write;

use std::cell::RefCell;
use std::collections::BTreeMap;

use acloud::ErrorKind;
use acloud::directory::{self, Party, PartyKind};
use acloud::log;
use acloud::prelude::*;

use crate::connected;
use crate::people;
use crate::store::{self, Wish};

pub use crate::store::{A_PORTION, last_place};

pub use delivery::{
    Absence, Act, Look, Rule, absence, rules, set_absence, set_rules, set_signature, signature,
};
pub use read::{
    Drawn, alone, drawn, failed, heads, inside, labelled, lately_read, letter, letters,
    letters_without_text, lines, marked, older, part, reach, senders, source, still, unanswered,
    unsure, within, written_to,
};
pub use types::{
    Contact, Fate, Folder, Group, Handed, Head, Identity, Kind, Letter, Part, Suggested, Taken,
    TalkPage,
};
pub use write::{
    Expelled, Marks, Outbound, Post, cancel, expel, handed, mark, move_to, save, send,
};

pub const TALKS_AT_ONCE: usize = 50;
const MOST_IN_A_GROUP: u32 = 100;
const FOUND_AT_ONCE: u32 = 50;
const GROUPS_OFFERED: usize = 3;
pub const LETTERS_AT_ONCE: usize = 20;

#[derive(Clone, Default)]
pub struct Narrow {
    pub folder: Option<String>,
    pub text: String,
    pub label: String,
    pub unread: bool,
    pub starred: bool,
}

#[derive(Clone)]
pub struct Folders(pub Vec<Folder>);

thread_local! {
    static OWNER: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub struct Before(Option<String>);

impl Drop for Before {
    fn drop(&mut self) {
        OWNER.set(self.0.take());
    }
}

pub fn set_owner(owner: Option<String>) -> Before {
    Before(OWNER.replace(owner))
}

pub fn on_behalf_of<T>(person: &str, work: impl FnOnce() -> Result<T>) -> Result<T> {
    let _before = set_owner(Some(person.to_owned()));
    work()
}

pub fn person() -> Result<String> {
    match OWNER.with_borrow(Clone::clone) {
        Some(owner) => Ok(owner),
        None => Ok(me()?.id),
    }
}

fn number(id: &str) -> Result<i64> {
    id.parse().map_err(|_| Error::not_found())
}

fn numbers(ids: &[String]) -> Vec<i64> {
    ids.iter().filter_map(|id| id.parse().ok()).collect()
}

fn names(ids: &[i64]) -> Vec<String> {
    ids.iter().map(i64::to_string).collect()
}

impl Folders {
    pub fn load() -> Result<Self> {
        let found = store::Box::open(&person()?)?;
        Ok(Self(found.0.into_iter().map(Folder::from).collect()))
    }

    pub fn of(&self, kind: Kind) -> Result<&str> {
        let mut all = self.0.iter();
        let found = all.find(|folder| folder.kind == kind);
        found
            .map(|folder| folder.id.as_str())
            .ok_or_else(Error::not_found)
    }

    pub fn get(&self, id: &str) -> Option<&Folder> {
        self.0.iter().find(|folder| folder.id == id)
    }
}

pub fn create_folder(name: &str) -> Result<Folder> {
    store::create(&person()?, name).map(Folder::from)
}

pub fn rename_folder(id: &str, name: &str) -> Result<()> {
    store::rename(&person()?, number(id)?, name)
}

pub fn delete_folder(id: &str) -> Result<()> {
    store::remove_folder(&person()?, number(id)?)
}

pub fn keywords() -> Result<Vec<String>> {
    store::labels(&person()?)
}

pub fn talks(narrow: &Narrow, after: Option<&str>, limit: u32) -> Result<TalkPage> {
    let wish = Wish {
        folder: narrow.folder.as_deref().map(number).transpose()?,
        text: narrow.text.clone(),
        label: narrow.label.clone(),
        unread: narrow.unread,
        starred: narrow.starred,
    };
    let page = store::talks(&person()?, &wish, after, limit)?;
    Ok(TalkPage {
        talks: names(&page.talks),
        places: page.places,
        next: page.next,
    })
}

pub fn recent(text: &str, limit: u32) -> Result<Vec<Contact>> {
    let wanted = text.trim().to_lowercase();
    let mut found: BTreeMap<String, (usize, Contact)> = BTreeMap::new();
    for line in store::recent(&person()?, text)? {
        for one in people::read(&line.text) {
            let whole = format!("{} {}", one.name, one.address).to_lowercase();
            if !one.address.contains('@') || !whole.contains(&wanted) {
                continue;
            }
            let place = found.len();
            let known = found.entry(one.address.to_lowercase());
            let known = known.or_insert((place, one.clone()));
            if known.1.name.is_empty() {
                known.1.name = one.name;
            }
        }
    }
    let mut found: Vec<(usize, Contact)> = found.into_values().collect();
    found.sort_by_key(|(place, _)| *place);
    found.truncate(limit as usize);
    Ok(found.into_iter().map(|(_, one)| one).collect())
}

pub fn are_strangers(addresses: &[String]) -> Result<bool> {
    let own = store::domains()?;
    let is_own = |address: &String| {
        store::parse_address(address).is_some_and(|mark| own.contains(&mark.domain))
    };
    if addresses.iter().any(is_own) {
        return Ok(false);
    }
    let addresses: Vec<&str> = addresses.iter().map(String::as_str).collect();
    let known = directory::by_address(&addresses)?;
    Ok(known.iter().all(Option::is_none))
}

fn others(group: &str) -> Result<Option<Vec<Party>>> {
    let own = connected::person_of(&person()?)?;
    let mut all = directory::members(group, None, MOST_IN_A_GROUP + 1)?;
    if all.len() > MOST_IN_A_GROUP as usize {
        return Ok(None);
    }
    all.retain(|one| one.id != own);
    Ok(Some(all))
}

pub fn groups(text: &str) -> Result<Vec<Suggested>> {
    if store::domains()?.is_empty() {
        return Ok(Vec::new());
    }
    let mut found = directory::find(text, FOUND_AT_ONCE)?;
    found.retain(|one| one.kind == PartyKind::Group);
    let mut offered = Vec::new();
    for one in found {
        let count = match others(&one.id) {
            Err(error) if error.kind() == ErrorKind::Internal => return Err(error),
            all => all.ok().flatten().map_or(0, |all| all.len()),
        };
        if count > 0 {
            offered.push(Suggested {
                name: one.name,
                address: String::new(),
                group: Some(Group { id: one.id, count }),
            });
        }
        if offered.len() == GROUPS_OFFERED {
            break;
        }
    }
    Ok(offered)
}

pub fn members(group: &str) -> Result<Vec<Contact>> {
    let all = others(group)?.ok_or_else(Error::not_found)?;
    let mut people = Vec::new();
    for one in all {
        let address = store::give(&one.id, &one.name)?.into_iter().next();
        people.extend(address.map(|address| Contact {
            name: one.name,
            address,
        }));
    }
    Ok(people)
}

pub fn colleagues(text: &str, limit: u32) -> Result<Vec<Contact>> {
    let found = match directory::find(text, limit) {
        Err(error) if error.kind() != ErrorKind::Internal => {
            log::info!("the directory does not answer: {error}");
            return Ok(Vec::new());
        }
        found => found?,
    };
    let own = connected::person_of(&person()?)?;
    let mut people = Vec::new();
    for one in found {
        if one.kind != PartyKind::User || one.id == own {
            continue;
        }
        let address = store::give(&one.id, &one.name)?.into_iter().next();
        people.extend(address.map(|address| Contact {
            name: one.name,
            address,
        }));
    }
    Ok(people)
}

pub fn identities() -> Result<Vec<Identity>> {
    Ok(mine()?.1)
}

pub fn mine() -> Result<(String, Vec<Identity>)> {
    if let Some(owner) = OWNER.with_borrow(Clone::clone) {
        let all = match connected::of(&owner)? {
            Some(row) => named(&name_of(&row.person), vec![row.address]),
            None => {
                let person = connected::person_of(&owner)?;
                named(&name_of(&person), store::addresses(&owner)?)
            }
        };
        return Ok((owner, all));
    }
    let me = me()?;
    let all = store::give(&me.id, &me.name)?;
    Ok((me.id, named(&me.name, all)))
}

fn name_of(person: &str) -> String {
    let me = me().ok().filter(|me| me.id == person);
    me.map_or_else(String::new, |me| me.name)
}

fn named(name: &str, all: Vec<String>) -> Vec<Identity> {
    let found = all
        .into_iter()
        .enumerate()
        .map(|(index, address)| Identity {
            address,
            name: name.to_owned(),
            default: index == 0,
        });
    found.collect()
}

pub struct News {
    pub token: String,
    pub talks: Vec<String>,
    pub more: bool,
}

pub fn newest() -> Result<i64> {
    store::newest()
}

pub fn news(token: &str, limit: u32) -> Result<News> {
    let found = store::news(&person()?, token, limit)?;
    Ok(News {
        token: found.token,
        talks: names(&found.talks),
        more: found.more,
    })
}
