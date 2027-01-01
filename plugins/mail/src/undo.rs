use acloud::prelude::*;

use crate::category::{self, Taught};
use crate::deeds;
use crate::mailbox::{self, Folders, Marks};
use crate::snooze;
use crate::spam::{self, Learned};
use crate::weight::{self, Weighed};

#[data]
#[derive(Default)]
pub struct Moved {
    pub folder: String,
    pub messages: Vec<String>,
}

#[data]
#[derive(Default)]
pub struct Marked {
    pub messages: Vec<String>,
    pub read: Option<bool>,
    pub starred: Option<bool>,
    #[serde(default)]
    pub add: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
}

#[data]
#[derive(Default)]
pub struct Undo {
    #[serde(default)]
    pub moved: Vec<Moved>,
    #[serde(default)]
    pub marked: Vec<Marked>,
    #[serde(default)]
    pub snoozed: Vec<String>,
    #[serde(default)]
    pub muted: Vec<String>,
    #[serde(default)]
    pub taught: Vec<Taught>,
    #[serde(default)]
    pub learned: Vec<Learned>,
    #[serde(default)]
    pub weighed: Vec<Weighed>,
    #[serde(default)]
    pub known: Vec<String>,
    #[serde(default)]
    pub rest: String,
}

#[data]
pub struct Undone {
    pub whole: bool,
}

pub fn unmute(person: &str, talk: &str) -> Result<()> {
    acloud::db::statement("DELETE FROM mute WHERE person = $1 AND thread = $2")
        .bind(person.to_owned())
        .bind(talk.to_owned())
        .execute()?;
    Ok(())
}

pub fn take_back(person: &str, folders: &Folders, undo: &Undo) -> Result<Undone> {
    let whole = undo.rest.is_empty() || deeds::call_off(person, &undo.rest)?;
    for talk in &undo.muted {
        unmute(person, talk)?;
    }
    for one in &undo.taught {
        category::teach(person, &one.address, one.before.as_deref())?;
    }
    for one in &undo.weighed {
        weight::set(person, &one.address, one.before)?;
    }
    for one in &undo.learned {
        spam::unlearn(person, one)?;
    }
    snooze::end(person, folders, &undo.snoozed)?;
    for moved in &undo.moved {
        folders.get(&moved.folder).ok_or_else(Error::not_found)?;
        mailbox::move_to(&moved.messages, &moved.folder)?;
    }
    for marked in &undo.marked {
        let marks = Marks {
            read: marked.read,
            starred: marked.starred,
            add: marked.add.clone(),
            remove: marked.remove.clone(),
        };
        mailbox::mark(&marked.messages, &marks)?;
    }
    Ok(Undone { whole })
}
