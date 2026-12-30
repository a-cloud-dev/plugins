mod batch;
mod pages;
mod types;

use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::ical::Word;
use crate::ical::said;
use crate::ical::tree::parse;
use crate::ical::{Dates, Entry};
use crate::importing::Imported;
use crate::invitations;
use crate::schedule::{self, People};
use crate::store::{self, Fault, Head};

pub use crate::schedule::{Edit, Left, Shared};
pub use crate::store::{Access, Watched};
pub use batch::Batch;
pub use pages::{between, held_between, held_in, series_between, tally};
pub use types::{
    Calendar, Details, Free, Key, Occurrence, Offer, Reminder, Reply, Role, Share, Span, Stored,
    Taken,
};

pub const AT_ONCE: usize = 200;
const EVENT: &str = "VEVENT";
const TASK: &str = "VTODO";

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

pub fn everything() -> Result<Vec<Calendar>> {
    seen(all()?)
}

pub struct Loaded {
    all: Vec<Access>,
    open: usize,
}

impl Loaded {
    pub fn new() -> Result<Self> {
        let mut all = all()?;
        all.sort_by_key(|one| !types::takes_events(one));
        let open = all
            .iter()
            .take_while(|one| types::takes_events(one))
            .count();
        Ok(Self { all, open })
    }

    pub fn all(&self) -> &[Access] {
        &self.all
    }

    pub fn open(&self) -> &[Access] {
        &self.all[..self.open]
    }

    pub fn calendars(self) -> Result<(Vec<Calendar>, Vec<Calendar>)> {
        let every = seen(self.all)?;
        Ok((every[..self.open].to_vec(), every))
    }
}

fn require_name(details: &Details) -> Result<()> {
    if details.name.trim().is_empty() {
        return Err(Error::invalid("a name is needed"));
    }
    Ok(())
}

pub fn create(details: Details) -> Result<Calendar> {
    made_with(details, Vec::new())
}

pub fn create_list(details: Details) -> Result<Calendar> {
    made_with(details, vec![TASK.to_owned()])
}

fn made_with(details: Details, components: Vec<String>) -> Result<Calendar> {
    require_name(&details)?;
    let name = Uuid::random().to_string();
    let patch = store::Patch::from(details);
    let made = store::create(&name, patch.into_details(), components)?;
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

pub fn one_of_mine(key: Key) -> Result<Stored> {
    if store::by_id(&key.calendar)?.role != Role::Owner {
        return Err(Error::denied());
    }
    one(key)?.ok_or_else(Error::not_found)
}

pub fn relocate(object: &Stored, calendar: &str) -> Result<()> {
    let held = everything()?;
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
    Ok(Imported::new(done.added, done.updated, done.skipped))
}

pub struct Following {
    pub objects: Vec<Stored>,
    pub count: usize,
    pub last: Option<Id>,
}

pub fn following(calendar: &str, after: Option<Id>) -> Result<Following> {
    let access = store::by_id(calendar)?;
    let (mut heads, last) = store::following(&access, after)?;
    let count = heads.len();
    heads.retain(|head| [EVENT, TASK].contains(&head.kind.as_str()));
    let heads = store::visible(&access, heads);
    Ok(Following {
        objects: stored(&access, heads)?,
        count,
        last,
    })
}

pub fn count(calendar: &str) -> Result<u32> {
    let access = store::by_id(calendar)?;
    u32::try_from(store::count(&access)?).map_err(Error::internal)
}

pub fn all() -> Result<Vec<Access>> {
    let own = store::own()?.into_iter().map(Access::own);
    Ok(own.chain(store::shared()?).collect())
}

pub fn open() -> Result<Vec<Access>> {
    Ok(all()?.into_iter().filter(types::takes_events).collect())
}

pub fn worded(calendars: &[&str], terms: &[String], limit: u32) -> Result<Vec<Key>> {
    let now = Timestamp::now().unix_seconds();
    let mut found = Vec::new();
    for calendar in calendars {
        let heads = store::worded(&store::by_id(calendar)?, terms, limit)?;
        found.extend(heads.into_iter().map(|head| (head, *calendar)));
    }
    found.sort_by_key(|(head, _)| {
        let ahead = head.starts.saturating_sub(now);
        ahead.max(now.saturating_sub(head.ends)).max(0)
    });
    let nearest = found.iter().take(limit as usize);
    Ok(nearest
        .map(|(head, calendar)| Key::new(calendar, &head.uid))
        .collect())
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

pub fn free_times(
    people: &[&str],
    (start, end): (Timestamp, Timestamp),
    except: Option<&schedule::Except>,
) -> Result<Vec<Free>> {
    let span = (start.unix_seconds(), end.unix_seconds());
    let found = schedule::busy(people, span, except);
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
