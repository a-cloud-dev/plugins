mod batch;
mod types;

use acloud::Timestamp;
use acloud::collections::{self as platform, Alarm, Filter, Kind, scheduling};
use acloud::prelude::*;
use acloud::sharing::Grantee;

pub use batch::Batch;
pub use types::{
    Calendar, Details, Free, Key, Occurrence, Reminder, Reply, Role, Share, Span, Stored, Taken,
};

pub const AT_ONCE: usize = 200;

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::COLLECTION_CHANGED)]
    fn calendar_changed(calendar: String) -> Result<()> {
        crate::around::changed(&calendar)
    }
}

#[acloud::on_alarm]
fn ring(alarm: Alarm) -> Result<()> {
    crate::around::remind(&Reminder {
        id: alarm.id,
        person: alarm.person,
        key: alarm.key.into(),
        title: alarm.title,
        start: alarm.start,
    })
}

pub fn calendars() -> Result<Vec<Calendar>> {
    Ok(platform::all(Kind::Calendar)?
        .into_iter()
        .filter(types::takes_events)
        .map(Calendar::from)
        .collect())
}

pub fn create(details: Details) -> Result<Calendar> {
    platform::create(Kind::Calendar, &details.sent()).map(Calendar::from)
}

pub fn update(calendar: &str, details: Details) -> Result<Calendar> {
    platform::update(calendar, &details.sent()).map(Calendar::from)
}

pub fn delete(calendar: &str) -> Result<()> {
    platform::delete(calendar)
}

pub fn leave(calendar: &str) -> Result<()> {
    platform::leave(calendar)
}

pub fn shares(calendar: &str) -> Result<Vec<Share>> {
    let found = platform::shares(calendar)?;
    Ok(found.into_iter().map(Share::from).collect())
}

pub fn grant(calendar: &str, grantee: &Grantee, role: Role) -> Result<()> {
    platform::grant(calendar, grantee, role.sent()).map(drop)
}

pub fn revoke(calendar: &str, share: &str) -> Result<()> {
    platform::revoke(calendar, share)
}

pub fn get(keys: &[Key]) -> Result<Vec<Stored>> {
    let mut wanted: Vec<_> = keys.iter().map(Key::sent).collect();
    let mut found = Vec::with_capacity(keys.len());
    while !wanted.is_empty() {
        let page = platform::get(&wanted)?;
        found.extend(page.items.into_iter().map(Stored::from));
        wanted = page.rest;
    }
    Ok(found)
}

pub fn one(key: Key) -> Result<Option<Stored>> {
    Ok(get(&[key])?.into_iter().next())
}

pub fn relocate(object: &Stored, calendar: &str) -> Result<()> {
    let held = calendars()?;
    let owner_of = |id: &str| {
        held.iter()
            .find(|found| found.id == id)
            .map(|one| &one.owner)
    };
    let batch = if owner_of(&object.key.calendar) == owner_of(calendar) {
        Batch::new().move_to(object, calendar)
    } else {
        Batch::new()
            .quietly()
            .remove(object)
            .add(calendar, &object.key.uid, object.data.clone())
    };
    batch.apply().map(drop)
}

pub fn events_of(calendar: &str) -> Result<Vec<Stored>> {
    const PAGE: u32 = 200;
    let mut events = Vec::new();
    let mut after = None;
    loop {
        let page = platform::objects(calendar, after.as_deref(), PAGE)?;
        let stored = page.items.into_iter().map(Stored::from);
        events.extend(stored.filter(|object| object.is_event));
        after = page.next;
        if after.is_none() {
            return Ok(events);
        }
    }
}

pub fn between(
    calendars: &[&str],
    start: Timestamp,
    end: Timestamp,
    after: Option<&str>,
) -> Result<Span> {
    platform::between(calendars, start, end, after).map(Span::from)
}

pub fn titled(calendars: &[&str], text: &str, limit: u32) -> Result<Vec<Key>> {
    let filter = Filter {
        text: Some(text.to_owned()),
        category: None,
    };
    let found = platform::entries(calendars, &filter, None, limit)?;
    Ok(found
        .items
        .into_iter()
        .map(|entry| entry.key.into())
        .collect())
}

pub fn respond(key: &Key, reply: Reply) -> Result<Vec<String>> {
    scheduling::respond(&key.sent(), reply.sent()).map(|applied| applied.not_notified)
}

pub fn my_addresses() -> Result<Vec<String>> {
    scheduling::my_addresses()
}

pub fn addresses(people: &[&str]) -> Result<Vec<String>> {
    scheduling::addresses(people)
}

pub fn free_times(people: &[&str], start: Timestamp, end: Timestamp) -> Result<Vec<Free>> {
    let found = scheduling::free_busy(people, start, end)?;
    Ok(found
        .into_iter()
        .map(|free| Free {
            person: free.person,
            visible: free.visible,
            taken: free
                .spans
                .into_iter()
                .map(|span| Taken {
                    start: span.start,
                    end: span.end,
                    tentative: span.tentative,
                })
                .collect(),
        })
        .collect())
}
