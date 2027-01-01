use acloud::ErrorKind;
use acloud::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ical::{self, Wish};
use crate::provider::{self, Batch, Key};
use crate::store;
use crate::tasks::{self, Asked, Shown};

const AT_ONCE: usize = 180;

#[derive(Serialize, Deserialize)]
pub struct Freed {
    pub uid: String,
    pub parent: String,
    #[serde(default)]
    pub etag: String,
}

#[derive(Serialize)]
pub struct Undone {
    pub kept: usize,
}

#[derive(Serialize)]
pub struct Cleared {
    pub gone: Vec<String>,
    pub freed: Vec<Freed>,
    pub more: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct List {
    pub calendar_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Back {
    pub calendar_id: String,
    pub gone: Vec<String>,
    pub freed: Vec<Freed>,
}

fn open_below<'a>(held: &'a [Shown], parent: &str) -> impl Iterator<Item = &'a Shown> {
    held.iter()
        .filter(move |one| one.task.done_at.is_none() && one.task.parent.as_deref() == Some(parent))
}

fn planned(held: &[Shown]) -> Cleared {
    let mut cleared = Cleared {
        gone: Vec::new(),
        freed: Vec::new(),
        more: false,
    };
    for task in held.iter().filter(|one| one.task.done_at.is_some()) {
        let used = cleared.gone.len() + cleared.freed.len();
        let room = AT_ONCE.saturating_sub(used);
        let below: Vec<Freed> = open_below(held, &task.uid)
            .take(room)
            .map(|one| Freed {
                uid: one.uid.clone(),
                parent: task.uid.clone(),
                etag: String::new(),
            })
            .collect();
        let is_whole = below.len() < room && open_below(held, &task.uid).count() == below.len();
        if room == 0 || (!is_whole && used > 0) {
            cleared.more = true;
            break;
        }
        cleared.freed.extend(below);
        if !is_whole {
            cleared.more = true;
            break;
        }
        cleared.gone.push(task.uid.clone());
    }
    cleared
}

pub fn remove(asked: &Asked) -> Result<Cleared> {
    Ok(Cleared {
        gone: tasks::remove(asked)?,
        freed: Vec::new(),
        more: false,
    })
}

pub fn clear(asked: &List) -> Result<Cleared> {
    let calendar = &asked.calendar_id;
    let mut cleared = planned(&tasks::held(calendar)?);
    let loose = Wish {
        parent: Some(None),
        ..Wish::default()
    };
    let freed = cleared.freed.iter();
    let freed: Vec<(String, Wish)> = freed.map(|one| (one.uid.clone(), loose.clone())).collect();
    tasks::rewrite(calendar, &freed)?;
    for one in &mut cleared.freed {
        let found = provider::one(Key::new(calendar, &one.uid))?;
        one.etag = found.map(|found| found.etag).unwrap_or_default();
    }
    tasks::drop_all(calendar, &cleared.gone)?;
    Ok(cleared)
}

fn thrown_back(calendar: &str, uids: &[String]) -> Result<usize> {
    let access = store::by_id(calendar)?;
    let mut batch = Batch::new();
    let mut lost = 0;
    for uid in uids {
        if provider::one(Key::new(calendar, uid))?.is_some() {
            continue;
        }
        match store::thrown_of(&access, uid) {
            Ok(data) => batch = batch.add(calendar, uid, data),
            Err(why) if why.kind() == ErrorKind::NotFound => lost += 1,
            Err(why) => return Err(why),
        }
    }
    batch.apply()?;
    Ok(lost)
}

fn is_untouched(calendar: &str, freed: &Freed) -> Result<bool> {
    let Some(found) = provider::one(Key::new(calendar, &freed.uid))? else {
        return Ok(false);
    };
    let has_parent = provider::one(Key::new(calendar, &freed.parent))?.is_some();
    let is_loose = ical::task(&found.data).is_some_and(|task| task.parent.is_none());
    Ok(has_parent && is_loose && found.etag == freed.etag)
}

pub fn unclear(asked: &Back) -> Result<Undone> {
    let calendar = &asked.calendar_id;
    if asked.gone.len() + asked.freed.len() > AT_ONCE {
        return Err(Error::invalid("too many tasks at once"));
    }
    let mut kept = thrown_back(calendar, &asked.gone)?;
    let mut held = Vec::new();
    for one in &asked.freed {
        if !is_untouched(calendar, one)? {
            kept += 1;
            continue;
        }
        let wish = Wish {
            parent: Some(Some(one.parent.clone())),
            ..Wish::default()
        };
        held.push((one.uid.clone(), wish));
    }
    tasks::rewrite(calendar, &held)?;
    Ok(Undone { kept })
}
