mod batch;
mod types;

use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::ical::Word;
use crate::ical::said;
use crate::ical::tree::parse;
use crate::ical::{Dates, Entry};
use crate::invitations;
use crate::schedule::{self, People};
use crate::store::{self, Access, Fault, Head};
use crate::transfer::Imported;

pub use crate::schedule::{Edit, Left, Shared};
pub use crate::store::Watched;
pub use batch::Batch;
pub use types::{
    Calendar, Details, Free, Key, Occurrence, Offer, Reminder, Reply, Role, Share, Span, Stored,
    Taken,
};

pub const AT_ONCE: usize = 200;
const LONGEST_SPAN: i64 = 427 * 86_400;
const PAGE: usize = 500;
const PAGE_BYTES: usize = 2 * 1024 * 1024;
const EVENT: &str = "VEVENT";

fn seen(all: Vec<Access>) -> Result<Vec<Calendar>> {
    let owners: Vec<String> = all.iter().map(|one| one.calendar.owner.clone()).collect();
    let people = acloud::people(&owners)?;
    let name = |id: &str| {
        let found = people.iter().find(|person| person.id == id);
        found.map(|person| person.name.clone()).unwrap_or_default()
    };
    Ok(all
        .into_iter()
        .map(|access| {
            let owner = name(&access.calendar.owner);
            Calendar::of(access, owner)
        })
        .collect())
}

fn view(access: Access) -> Result<Calendar> {
    let found = seen(vec![access])?.into_iter().next();
    found.ok_or_else(Error::not_found)
}

pub fn begin() -> Result<()> {
    store::begin()
}

pub fn is_untouched() -> Result<bool> {
    store::is_untouched()
}

pub fn calendars() -> Result<Vec<Calendar>> {
    seen(open()?)
}

fn require_name(details: &Details) -> Result<()> {
    if details.name.trim().is_empty() {
        return Err(Error::invalid("a name is needed"));
    }
    Ok(())
}

pub fn create(details: Details) -> Result<Calendar> {
    require_name(&details)?;
    let name = Uuid::random().to_string();
    let patch = store::Patch::from(details);
    let made = store::create(&name, patch.into_details(), Vec::new())?;
    view(Access::own(made))
}

pub fn update(calendar: &str, details: Details) -> Result<Calendar> {
    require_name(&details)?;
    let access = store::by_id(calendar)?;
    if !access.role.can_manage() {
        return Err(Error::denied());
    }
    store::update(&access.calendar, details.into())?;
    store::tell(&access.calendar)?;
    view(store::by_id(calendar)?)
}

pub fn delete(calendar: &str) -> Result<()> {
    let access = store::by_id(calendar)?;
    if access.role != Role::Owner {
        return Err(Error::denied());
    }
    Ok(store::delete(&access.calendar)?)
}

pub fn leave(calendar: &str) -> Result<()> {
    Ok(store::leave(&store::by_id(calendar)?)?)
}

pub fn offers() -> Result<Vec<Offer>> {
    let (listed, all): (Vec<bool>, Vec<Access>) = store::offers()?
        .into_iter()
        .map(|offer| (offer.is_listed, offer.access))
        .unzip();
    let calendars = seen(all)?.into_iter().zip(listed);
    Ok(calendars
        .map(|(calendar, is_listed)| Offer {
            calendar,
            is_listed,
        })
        .collect())
}

pub fn list(calendar: &str, is_listed: bool) -> Result<()> {
    Ok(store::list(&store::by_id(calendar)?, is_listed)?)
}

pub fn watched(calendar: &str) -> Result<Watched> {
    store::watched(&store::by_id(calendar)?).map_err(Error::from)
}

pub fn watch(calendar: &str, wanted: Watched) -> Result<()> {
    store::watch(&store::by_id(calendar)?, wanted).map_err(Error::from)
}

pub fn shares(calendar: &str) -> Result<Vec<Share>> {
    let found = store::shares(&store::by_id(calendar)?)?;
    Ok(found.into_iter().map(Share::from).collect())
}

pub fn grant(calendar: &str, grantee: &Grantee, role: Role) -> Result<()> {
    Ok(store::grant(&store::by_id(calendar)?, grantee, role)?)
}

pub fn revoke(calendar: &str, share: &str) -> Result<()> {
    let share = share.parse().map_err(|_| Error::not_found())?;
    Ok(store::revoke(&store::by_id(calendar)?, share)?)
}

fn stored(access: &Access, heads: Vec<Head>) -> Result<Vec<Stored>> {
    let objects = store::texts(access, heads)?;
    Ok(objects
        .into_iter()
        .map(|object| Stored::of(access.role, object))
        .collect())
}

pub fn get(keys: &[Key]) -> Result<Vec<Stored>> {
    let mut wanted: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for key in keys {
        let uids = wanted.entry(&key.calendar).or_default();
        uids.push(key.uid.clone());
    }
    let mut found = Vec::with_capacity(keys.len());
    for (calendar, uids) in wanted {
        let access = store::by_id(calendar)?;
        let heads = store::visible(&access, store::of_uids(&access, &uids)?);
        found.extend(stored(&access, heads)?);
    }
    let place = |object: &Stored| keys.iter().position(|key| *key == object.key);
    found.sort_by_key(place);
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
    batch.apply()
}

pub fn take_in(calendar: &str, entries: &[Entry]) -> Result<Imported> {
    let access = store::by_id(calendar)?;
    let texts: Vec<&str> = entries.iter().map(|entry| entry.data.as_str()).collect();
    let done = store::take_in(&access, &texts)?;
    store::tell(&access.calendar)?;
    Ok(Imported {
        added: done.added,
        updated: done.updated,
        skipped: done.skipped,
    })
}

pub fn events_of(calendar: &str) -> Result<Vec<Stored>> {
    let access = store::by_id(calendar)?;
    let mut heads = store::all(&access)?;
    heads.retain(|head| head.kind == EVENT);
    stored(&access, heads)
}

fn first_page(mut heads: Vec<Head>, after: i64) -> (Vec<Head>, Option<String>) {
    heads.retain(|head| head.id.get() > after);
    heads.sort_by_key(|head| head.id);
    let mut bytes = 0;
    let fitting = heads.iter().take(PAGE).take_while(|head| {
        let is_first = bytes == 0;
        bytes += usize::try_from(head.size).unwrap_or(PAGE_BYTES);
        is_first || bytes <= PAGE_BYTES
    });
    let count = fitting.count();
    let has_more = count < heads.len();
    heads.truncate(count);
    let last = heads.last().filter(|_| has_more);
    let next = last.map(|head| head.id.to_string());
    (heads, next)
}

fn spanned(open: &[Access], heads: Vec<Head>, (from, to): (i64, i64)) -> Result<Span> {
    let mut span = Span::default();
    for object in store::texts_of(open, heads)? {
        let taken = store::between(&object, from, to);
        if taken.is_empty() {
            continue;
        }
        let calendar = object.head.calendar;
        let Some(access) = open.iter().find(|one| one.calendar.id == calendar) else {
            continue;
        };
        let event = Stored::of(access.role, object);
        let at = Timestamp::from_unix_seconds;
        span.occurrences
            .extend(taken.into_iter().map(|(start, end)| Occurrence {
                key: event.key.clone(),
                start: at(start),
                end: at(end),
            }));
        span.events.push(event);
    }
    Ok(span)
}

pub fn tally(calendar: &Access, span: (i64, i64), zone: &str) -> Result<Vec<store::Tally>> {
    store::tally(calendar, span, zone)
}

pub fn series_between(calendar: &Access, (from, to): (i64, i64)) -> Result<Span> {
    let heads = store::series_in_range(calendar, EVENT, from, to)?;
    spanned(std::slice::from_ref(calendar), heads, (from, to))
}

fn read(open: &[Access], (from, to): (i64, i64), after: Option<&str>) -> Result<Span> {
    if from >= to || to - from > LONGEST_SPAN {
        return Err(Error::invalid("ask for at most 14 months at a time"));
    }
    let after = after.map_or(Ok(0), str::parse);
    let after = after.map_err(|_| Error::invalid("this page does not exist"))?;
    let heads = store::in_ranges(open, EVENT, from, to)?;
    let (heads, next) = first_page(heads, after);
    Ok(Span {
        next,
        ..spanned(open, heads, (from, to))?
    })
}

pub fn open() -> Result<Vec<Access>> {
    let own = store::own()?.into_iter().map(Access::own);
    let all = own.chain(store::shared()?);
    Ok(all.filter(types::takes_events).collect())
}

pub fn held_between(span: (i64, i64), after: Option<&str>) -> Result<Span> {
    read(&open()?, span, after)
}

pub fn between(
    calendars: &[&str],
    start: Timestamp,
    end: Timestamp,
    after: Option<&str>,
) -> Result<Span> {
    let open: Vec<Access> = calendars
        .iter()
        .map(|id| store::by_id(id).map_err(Error::from))
        .collect::<Result<_>>()?;
    read(&open, (start.unix_seconds(), end.unix_seconds()), after)
}

pub fn titled(calendars: &[&str], text: &str, limit: u32) -> Result<Vec<Key>> {
    let mut found = Vec::new();
    for calendar in calendars {
        let heads = store::titled(&store::by_id(calendar)?, text, limit)?;
        found.extend(heads.iter().map(|head| Key::new(calendar, &head.uid)));
    }
    found.truncate(limit as usize);
    Ok(found)
}

pub fn respond(key: &Key, reply: Reply, word: &Word, dates: &Dates<'_>) -> Result<Vec<String>> {
    let access = store::by_id(&key.calendar)?;
    if access.role != Role::Owner {
        return Err(Error::denied());
    }
    let held = get(std::slice::from_ref(key))?;
    let held = held.first().ok_or_else(Error::not_found)?;
    let root = parse(&held.data).map_err(|error| Error::invalid(error.to_string()))?;
    let people = People::named_in(&[Some(&root)])?;
    let own = invitations::mine()?;
    let is_me = |address: &str| {
        people.is(&access.calendar.owner, address)
            || own.iter().any(|mine| mine.eq_ignore_ascii_case(address))
    };
    let not_told = people.organizer_not_told(&root, &access.calendar.owner)?;
    if not_told.is_some() && matches!(dates, Dates::From(_)) {
        let reason = "answer an organizer outside for one date or for all";
        return Err(Error::invalid(reason));
    }
    let answered = said::answered(root, dates, is_me, (reply.word(), word))?;
    let root = answered.ok_or_else(|| Error::invalid("you are not invited"))?;
    let data = root.render();
    if data == held.data {
        return Ok(Vec::new());
    }
    Batch::new().replace(held, data).apply()?;
    Ok(not_told.into_iter().collect())
}

pub fn forward(key: &Key, guests: &[&str]) -> Result<()> {
    let access = store::by_id(&key.calendar)?;
    let found = store::of_uids(&access, std::slice::from_ref(&key.uid))?;
    let head = found.first().ok_or_else(Error::not_found)?;
    schedule::forward(&access, &head.name, guests).map_err(Error::from)
}

pub fn shared(copy: &Stored) -> Result<Shared> {
    let access = store::by_id(&copy.key.calendar)?;
    if access.role != Role::Owner {
        return Err(Error::denied());
    }
    schedule::shared(&copy.data).map_err(Error::from)
}

pub fn write_shared(home: &Shared, edits: &[Edit<'_>]) -> Result<Vec<Option<Left>>> {
    schedule::write(home, edits).map_err(Error::from)
}

pub fn my_addresses() -> Result<Vec<String>> {
    let account = store::my_account()?.ok_or_else(Error::denied)?;
    Ok(vec![schedule::address(&account)])
}

pub fn addresses(people: &[&str]) -> Result<Vec<String>> {
    let accounts = store::accounts(people)?;
    accounts
        .into_iter()
        .map(|account| Ok(schedule::address(&account.ok_or_else(Error::not_found)?)))
        .collect()
}

pub fn free_times(people: &[&str], start: Timestamp, end: Timestamp) -> Result<Vec<Free>> {
    let found = schedule::busy(people, start.unix_seconds(), end.unix_seconds());
    let at = Timestamp::from_unix_seconds;
    Ok(found
        .map_err(|fault: Fault| Error::from(fault))?
        .into_iter()
        .map(|busy| Free {
            person: busy.person,
            visible: busy.is_visible,
            taken: busy
                .taken
                .into_iter()
                .map(|span| Taken {
                    start: at(span.start),
                    end: at(span.end),
                    tentative: span.is_tentative,
                })
                .collect(),
        })
        .collect())
}
