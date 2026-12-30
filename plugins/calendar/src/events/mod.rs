mod by_guest;
mod commit;
pub mod days;
pub mod edit;
pub mod range;
pub mod search;
pub mod trash;
pub mod undo;

use acloud::prelude::*;
use serde::Serialize;

use crate::files;
use crate::ical::{self, EventView};
use crate::provider::{self, Key, Stored};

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
    fn nothing_shown() -> Self {
        Self {
            status: Status::Done,
            ..Self::stale()
        }
    }

    fn stale() -> Self {
        Self {
            status: Status::Stale,
            change_id: None,
            changes: Vec::new(),
            not_notified: Vec::new(),
        }
    }
}

fn found(calendar: &str, uid: &str) -> Result<Option<Stored>> {
    provider::one(Key::new(calendar, uid))
}

fn one(calendar: &str, uid: &str) -> Result<Stored> {
    let object = found(calendar, uid)?.ok_or_else(Error::not_found)?;
    if object.masked {
        return Err(Error::denied());
    }
    Ok(object)
}

fn shown(object: &Stored) -> Result<EventView> {
    ical::view(&object.data, &object.key.calendar).map(files::veiled)
}

fn readable(object: &Stored) -> Result<EventView> {
    shown(object).map(EventView::shortened)
}
