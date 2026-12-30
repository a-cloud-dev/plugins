use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{from_str, to_string};

use crate::access::Held;
use crate::entries::MOST_TEXT;
use crate::language::refuse;
use crate::long::{self, Place};
use crate::tables::Project;
use crate::{anchors, entries, history, people, remarks};

#[data]
#[derive(Default)]
pub struct State {
    pub files: BTreeMap<String, String>,
    #[serde(default)]
    pub decided: BTreeMap<String, bool>,
    #[serde(default)]
    pub partly: BTreeSet<String>,
}

#[data]
pub struct Saved {
    pub version: u64,
    pub is_too_long: bool,
}

pub fn state(project: Id) -> Result<State> {
    let ids: Vec<(Id,)> =
        statement("SELECT id FROM entry WHERE project = $1 AND kind = 'text' ORDER BY id")
            .bind(project)
            .rows()?;
    let mut files = BTreeMap::new();
    for (id,) in ids {
        files.insert(id.to_string(), long::read(Place::Entry, id)?);
    }
    Ok(State {
        files,
        ..State::default()
    })
}

pub fn is_busy(held: &Held, anyway: bool) -> Result<bool> {
    if save(held, false)?.is_too_long {
        return Err(refuse(
            "A text is longer than 2 MB and cannot be saved. Split it first",
            "Ein Text ist länger als 2 MB und lässt sich nicht speichern. Teile ihn zuerst",
        ));
    }
    Ok(!anyway && has_more(held.project.id)?)
}

pub fn settled(held: &Held, anyway: bool) -> Result<()> {
    match is_busy(held, anyway)? {
        true => Err(Error::conflict("busy")),
        false => Ok(()),
    }
}

fn has_more(project: Id) -> Result<bool> {
    let room = Project::item(project).live().read()?;
    Ok(room.version != room.snapshot_version)
}

pub fn begin(project: Id) -> Result<()> {
    let state = to_string(&state(project)?)?;
    Project::item(project).live().seed(&state).map(drop)
}

pub fn start_again(project: Id) -> Result<()> {
    Project::item(project).live().clear()?;
    statement("UPDATE project SET saved = 0 WHERE id = $1")
        .bind(project)
        .execute()?;
    begin(project)
}

pub fn bring(held: &Held, entry: Id) -> Result<()> {
    let project = held.project.id;
    let entry = entries::get(project, entry)?;
    history::hold(project)?;
    let is_there = Project::item(project)
        .live()
        .read()?
        .snapshot
        .and_then(|state| from_str::<State>(&state).ok())
        .is_some_and(|state| {
            let id = entry.id.to_string();
            state.files.contains_key(&id) && !state.partly.contains(&id)
        });
    if is_there || entry.kind != "text" {
        return Ok(());
    }
    settled(held, false)?;
    start_again(project)
}

pub fn save(held: &Held, has_written: bool) -> Result<Saved> {
    let id = held.project.id;
    history::hold(id)?;
    if has_written {
        people::name_writer(id, &held.me)?;
    }
    let project = Project::get(id)?;
    let room = Project::item(id).live().read()?;
    let version = i64::try_from(room.snapshot_version)?;
    let Some(state) = room.snapshot.filter(|_| version != project.saved) else {
        return Ok(Saved {
            version: room.snapshot_version,
            is_too_long: false,
        });
    };
    let state: State = from_str(&state)
        .map_err(|_| Error::invalid("the state of the room is not what this app writes"))?;
    remarks::agree(id, &state.decided)?;
    let is_too_long = state.files.values().any(|body| body.len() > MOST_TEXT);
    if write(&project, state)? {
        people::changed(id, has_written.then_some(held.me.as_str()))?;
    }
    if !is_too_long {
        statement("UPDATE project SET saved = $2 WHERE id = $1")
            .bind(id)
            .bind(version)
            .execute()?;
    }
    Ok(Saved {
        version: room.snapshot_version,
        is_too_long,
    })
}

fn write(project: &Project, state: State) -> Result<bool> {
    let mut is_changed = false;
    for (id, body) in state.files {
        if state.partly.contains(&id) {
            continue;
        }
        let Ok(id) = id.parse::<Id>() else { continue };
        let held: Option<(Id,)> =
            statement("SELECT id FROM entry WHERE id = $1 AND project = $2 AND kind = 'text'")
                .bind(id)
                .bind(project.id)
                .one()?;
        if held.is_none() || body.len() > MOST_TEXT {
            continue;
        }
        let before = long::read(Place::Entry, id)?;
        if before == body {
            continue;
        }
        if !is_changed {
            history::before_change(project)?;
            is_changed = true;
        }
        anchors::follow(id, &before, &body)?;
        long::write(id, &body)?;
    }
    Ok(is_changed)
}
