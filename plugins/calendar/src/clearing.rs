use acloud::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ical::Wish;
use crate::provider::{self, Batch, Key};
use crate::store;
use crate::tasks::{self, Shown};

const AT_ONCE: usize = 180;

#[derive(Serialize, Deserialize)]
pub struct Freed {
    pub uid: String,
    pub parent: String,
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
    held.iter().filter(move |one| {
        one.task.done_at.is_none() && one.task.parent.as_deref() == Some(parent)
    })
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

pub fn clear(asked: &List) -> Result<Cleared> {
    let calendar = &asked.calendar_id;
    let cleared = planned(&tasks::held(calendar)?);
    let loose = Wish {
        parent: Some(None),
        ..Wish::default()
    };
    let freed = cleared.freed.iter();
    let freed: Vec<(String, Wish)> = freed.map(|one| (one.uid.clone(), loose.clone())).collect();
    tasks::rewrite(calendar, &freed)?;
    tasks::drop_all(calendar, &cleared.gone)?;
    Ok(cleared)
}

fn thrown_back(calendar: &str, uids: &[String]) -> Result<()> {
    let access = [store::by_id(calendar)?];
    let mut batch = Batch::new();
    for uid in uids {
        if provider::one(Key::new(calendar, uid))?.is_none() {
            let data = store::thrown_of(&access[0], uid)?;
            batch = batch.add(calendar, uid, data);
        }
    }
    batch.apply()
}

pub fn unclear(asked: &Back) -> Result<()> {
    let calendar = &asked.calendar_id;
    if asked.gone.len() + asked.freed.len() > AT_ONCE {
        return Err(Error::invalid("too many tasks at once"));
    }
    thrown_back(calendar, &asked.gone)?;
    let held: Vec<(String, Wish)> = asked
        .freed
        .iter()
        .map(|one| {
            let wish = Wish {
                parent: Some(Some(one.parent.clone())),
                ..Wish::default()
            };
            (one.uid.clone(), wish)
        })
        .collect();
    tasks::rewrite(calendar, &held)
}
