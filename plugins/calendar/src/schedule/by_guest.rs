use acloud::prelude::*;

use super::deliver::deliver;
use super::news;
use super::original::{Original, original};
use super::prepare::prepare_by;
use super::read::head;
use crate::ical::may_change;
use crate::store::{self, Calendar, Condition, Fault, Outcome};

const NOT_WISHED: Fault = Fault::Denied("The organizer does not want guests to change the event");

pub struct Shared {
    pub calendar: Calendar,
    pub name: String,
    pub etag: String,
    pub data: String,
    boss: String,
}

pub struct Edit<'a> {
    pub uid: &'a str,
    pub before: Option<&'a Shared>,
    pub after: Option<&'a str>,
}

pub struct Left {
    pub etag: String,
    pub data: String,
}

pub fn shared(copy: &str) -> Outcome<Shared> {
    let Original { boss, held, root } = original(copy)?;
    if !head(&root).is_some_and(may_change) {
        return Err(NOT_WISHED);
    }
    Ok(Shared {
        etag: held.object.head.etag(),
        name: held.object.head.name,
        data: held.object.data,
        calendar: held.calendar,
        boss: boss.id,
    })
}

fn change(home: &Shared, edit: &Edit<'_>, person: &str) -> Outcome<Option<Left>> {
    let calendar = &home.calendar;
    let old = edit.before.map(|before| before.data.as_str());
    let prepared = prepare_by(&home.boss, Some(person), old, edit.after)?;
    let text = prepared.text;
    let kept = match (edit.before, &text) {
        (Some(before), None) => {
            store::remove(
                calendar,
                &before.name,
                &Condition::OneOf(vec![before.etag.clone()]),
            )?;
            None
        }
        (Some(before), Some(text)) => {
            let known = Condition::OneOf(vec![before.etag.clone()]);
            Some(store::put(calendar, &before.name, text, &known)?)
        }
        (None, Some(text)) => {
            let name = store::free_name(calendar, edit.uid)?;
            Some(store::put(calendar, &name, text, &Condition::Absent)?)
        }
        (None, None) => None,
    };
    deliver(&prepared.letters)?;
    news::tell(calendar, old, text.as_deref())?;
    Ok(kept.zip(text).map(|(kept, data)| Left {
        etag: kept.etag,
        data,
    }))
}

pub fn write(home: &Shared, edits: &[Edit<'_>]) -> Outcome<Vec<Option<Left>>> {
    let person = me()?.id;
    store::whole(|| {
        let left = edits.iter().map(|edit| change(home, edit, &person));
        let left = left.collect::<Outcome<Vec<_>>>()?;
        store::tell(&home.calendar)?;
        Ok(left)
    })
}
