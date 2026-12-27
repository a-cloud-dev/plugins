use acloud::Timestamp;
use acloud::prelude::*;
use serde::{Deserialize, Serialize};

use crate::ical::{self, Task, Wish};
use crate::provider::{self, Batch, Key, Stored};
use crate::room::{self, Room};
use crate::store;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    pub calendar_id: String,
    pub uid: String,
    #[serde(flatten)]
    pub task: Task,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    pub calendar_id: String,
    pub uid: String,
    pub move_to: Option<String>,
    #[serde(default)]
    pub wish: Wish,
}

impl Shown {
    pub fn of(calendar_id: String, uid: String, data: &str) -> Option<Self> {
        let task = ical::task(data)?;
        Some(Self {
            calendar_id,
            uid,
            task,
        })
    }
}

pub fn list() -> Result<Vec<Shown>> {
    let held = store::tasks(&provider::open()?)?.into_iter();
    let shown = held.filter_map(|one| Shown::of(one.calendar, one.uid, &one.data));
    let mut room = Room::of(room::TASKS);
    shown
        .filter_map(|task| {
            room.takes(&task)
                .map(|fits| fits.then_some(task))
                .transpose()
        })
        .collect()
}

fn one(calendar: &str, uid: &str) -> Result<Stored> {
    let found = provider::one(Key::new(calendar, uid))?.ok_or_else(Error::not_found)?;
    match ical::task(&found.data) {
        Some(_) if found.masked => Err(Error::denied()),
        Some(_) => Ok(found),
        None => Err(Error::not_found()),
    }
}

fn now() -> i64 {
    Timestamp::now().unix_seconds()
}

pub fn put_back(calendar: &str, uid: &str, data: String) -> Result<()> {
    Batch::new().add(calendar, uid, data).apply()
}

pub fn create(asked: &Asked) -> Result<Shown> {
    if asked.uid.parse::<Uuid>().is_err() {
        return Err(Error::invalid("the task needs a UUID"));
    }
    let data = ical::new_task(&asked.uid, &asked.wish, now())?;
    put_back(&asked.calendar_id, &asked.uid, data)?;
    shown(&asked.calendar_id, &asked.uid)
}

fn shown(calendar: &str, uid: &str) -> Result<Shown> {
    let found = one(calendar, uid)?;
    let key = found.key;
    Shown::of(key.calendar, key.uid, &found.data).ok_or_else(Error::not_found)
}

pub fn change(asked: &Asked) -> Result<Shown> {
    let found = one(&asked.calendar_id, &asked.uid)?;
    let data = ical::changed_task(&found.data, &asked.wish, now())?;
    Batch::new().replace(&found, data).apply()?;
    let home = asked.move_to.as_ref().unwrap_or(&asked.calendar_id);
    if *home != asked.calendar_id {
        provider::relocate(&one(&asked.calendar_id, &asked.uid)?, home)?;
    }
    shown(home, &asked.uid)
}

pub fn remove(asked: &Asked) -> Result<()> {
    let found = one(&asked.calendar_id, &asked.uid)?;
    Batch::new().remove(&found).apply()
}
