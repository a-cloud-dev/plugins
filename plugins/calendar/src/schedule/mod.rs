mod address;
mod busy;
mod compare;
mod deliver;
mod prepare;
mod read;

pub use address::{People, address, key_of};
pub use busy::{Busy, busy};
pub use deliver::answer;

use crate::store::{self, Access, Condition, Kept, Outcome};

pub struct Written {
    pub kept: Kept,
    pub not_told: Vec<String>,
}

fn earlier(access: &Access, name: &str) -> Outcome<Option<String>> {
    access.require_write()?;
    let found = store::to_change(access, name)?;
    Ok(found.map(|object| object.data))
}

pub fn put(access: &Access, name: &str, data: &str, condition: &Condition) -> Outcome<Written> {
    let calendar = &access.calendar;
    let old = earlier(access, name)?;
    let prepared = prepare::prepare(&calendar.owner, old.as_deref(), Some(data))?;
    let text = prepared.text.as_deref().unwrap_or(data);
    let kept = store::whole(|| {
        let kept = store::put(calendar, name, text, condition)?;
        deliver::deliver(&prepared.letters)?;
        Ok(kept)
    })?;
    Ok(Written {
        kept,
        not_told: prepared.not_told,
    })
}

pub fn remove(access: &Access, name: &str, condition: &Condition) -> Outcome<Vec<String>> {
    let calendar = &access.calendar;
    let old = earlier(access, name)?;
    let prepared = prepare::prepare(&calendar.owner, old.as_deref(), None)?;
    store::whole(|| {
        store::remove(calendar, name, condition)?;
        deliver::deliver(&prepared.letters)
    })?;
    Ok(prepared.not_told)
}
