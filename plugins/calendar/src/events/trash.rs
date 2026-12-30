use acloud::Timestamp;
use acloud::prelude::*;
use serde::Serialize;

use super::commit::{Write, commit, unless_stale};
use super::{Changes, found};
use crate::files;
use crate::ical::{self, EventView};
use crate::provider;
use crate::store::{self, Access};
use crate::tasks::{self, Shown};

#[acloud::data]
pub struct Asked {
    pub before: Option<Id>,
}

#[derive(Serialize)]
pub struct Thrown {
    pub id: Id,
    pub at: Timestamp,
    pub event: Option<EventView>,
    pub task: Option<Shown>,
}

#[derive(Serialize)]
pub struct Page {
    pub thrown: Vec<Thrown>,
    pub next: Option<Id>,
}

fn writable() -> Result<Vec<Access>> {
    let all = provider::everything()?.into_iter();
    let own = all.filter(|found| found.can_write());
    own.map(|found| Ok(store::by_id(&found.id)?)).collect()
}

pub fn list(asked: &Asked) -> Result<Page> {
    let page = store::thrown(&writable()?, asked.before)?;
    let thrown = page.thrown.into_iter().map(|one| Thrown {
        id: one.id,
        at: Timestamp::from_unix_seconds(one.at),
        event: ical::view(&one.data, &one.calendar)
            .ok()
            .map(files::veiled)
                .map(EventView::shortened),
        task: Shown::of(one.calendar, one.uid, &one.data),
    });
    let thrown = thrown.filter(|one| one.event.is_some() || one.task.is_some());
    Ok(Page {
        thrown: thrown.collect(),
        next: page.next,
    })
}

fn back(id: Id) -> Result<Changes> {
    let thrown = store::one_thrown(&writable()?, id)?;
    if found(&thrown.calendar, &thrown.uid)?.is_some() {
        return Err(Error::conflict("the event is in the calendar already"));
    }
    if ical::task(&thrown.data).is_some() {
        tasks::put_back(&thrown.calendar, &thrown.uid, thrown.data)?;
        return Ok(Changes::nothing_shown());
    }
    commit(&[Write::Add {
        data: ical::renewed(&thrown.data, None)?,
        calendar: thrown.calendar,
        uid: thrown.uid,
    }])
}

pub fn restore(id: Id) -> Result<Changes> {
    unless_stale(back(id))
}

pub fn drop_for_good(id: Option<Id>) -> Result<()> {
    store::drop_thrown(&writable()?, id)
}
