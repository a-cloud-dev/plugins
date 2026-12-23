mod commit;
pub mod days;
pub mod edit;
pub mod range;
pub mod search;
pub mod undo;

use acloud::collections::{self, Key, Object};
use acloud::prelude::*;
use serde::Serialize;

use crate::ical::{self, EventView};

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Done,
    Stale,
}

#[derive(Serialize)]
pub struct Change {
    pub id: String,
    pub after: Option<EventView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changes {
    pub status: Status,
    pub change_id: Option<String>,
    pub changes: Vec<Change>,
    pub not_notified: Vec<String>,
}

impl Changes {
    fn stale() -> Self {
        Self {
            status: Status::Stale,
            change_id: None,
            changes: Vec::new(),
            not_notified: Vec::new(),
        }
    }
}

fn found(calendar: &str, uid: &str) -> Result<Option<Object>> {
    let key = Key::new(calendar, uid);
    Ok(collections::get(&[key])?.items.into_iter().next())
}

fn one(calendar: &str, uid: &str) -> Result<Object> {
    let object = found(calendar, uid)?.ok_or_else(Error::not_found)?;
    if object.masked {
        return Err(Error::denied());
    }
    Ok(object)
}

fn shown(object: &Object) -> Result<EventView> {
    ical::view(&object.data, &object.key.collection)
}
