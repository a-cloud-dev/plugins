mod address;
mod busy;
mod by_guest;
mod compare;
mod deliver;
mod except;
mod forward;
mod hours;
mod news;
mod original;
mod prepare;
mod read;
mod silent;

pub use address::{People, address, key_of};
pub use busy::{Busy, busy};
pub use by_guest::{Edit, Left, Shared, shared, write};
pub use except::Except;
pub use forward::forward;
pub use silent::{is_off, own_address};

use crate::store::{self, Access, Condition, Kept, Outcome, Transfer};

pub struct Written {
    pub kept: Kept,
    pub before: Option<String>,
    pub after: String,
}

pub fn is_organized_outside(owner: &str, data: &str) -> acloud::Result<bool> {
    let Some(root) = read::tree(Some(data)) else {
        return Ok(false);
    };
    let people = People::named_in(&[Some(&root)])?;
    Ok(people.organizer_not_told(&root, owner)?.is_some())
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
    let after = prepared.text.unwrap_or_else(|| data.to_owned());
    let kept = store::whole(|| {
        let kept = store::put(calendar, name, &after, condition)?;
        deliver::deliver(&prepared.letters)?;
        news::tell(calendar, old.as_deref(), Some(&after))?;
        Ok(kept)
    })?;
    Ok(Written {
        kept,
        before: old,
        after,
    })
}

pub fn remove(access: &Access, name: &str, condition: &Condition) -> Outcome<Option<String>> {
    let calendar = &access.calendar;
    let old = earlier(access, name)?;
    let prepared = prepare::prepare(&calendar.owner, old.as_deref(), None)?;
    store::whole(|| {
        store::remove(calendar, name, condition)?;
        deliver::deliver(&prepared.letters)?;
        news::tell(calendar, old.as_deref(), None)
    })?;
    Ok(old)
}

pub fn transfer(plan: &Transfer<'_>) -> Outcome<Kept> {
    store::whole(|| {
        let kept = store::transfer(plan)?;
        if plan.from.id == plan.to.id {
            return Ok(kept);
        }
        let access = Access::own(plan.to.clone());
        let Some(object) = store::to_change(&access, plan.new_name)? else {
            return Ok(kept);
        };
        if plan.is_move {
            news::tell(plan.from, Some(&object.data), None)?;
        }
        news::tell(plan.to, None, Some(&object.data))?;
        Ok(kept)
    })
}
