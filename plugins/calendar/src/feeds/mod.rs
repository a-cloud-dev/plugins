mod holidays;
mod source;

use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use acloud::{ErrorKind, Timestamp, fetch};

use crate::calendars::{self, CalendarView};
use crate::ical::{self, Index};
use crate::provider::{self, Details};
use crate::store::{self, Fed};
use crate::work::jobs;

pub use holidays::Region;
use source::Source;

const PATIENCE: Duration = Duration::from_secs(20);
const LARGEST: u64 = 8 * 1024 * 1024;
const IN_A_REQUEST: usize = 200;
const IN_A_JOB: usize = 400;
const BYTES_AT_ONCE: u64 = 500 * 1024;
const KIND: &str = "text/calendar";
const KINDS: [&str; 1] = ["VEVENT"];
const HOUR: i64 = 3_600;
const WEB_EVERY: i64 = 3 * HOUR;
const DAYS_EVERY: i64 = 7 * 24 * HOUR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Refused,
    Silent,
    Missing,
    Unreadable,
    Large,
}

impl Trouble {
    fn of(error: &Error) -> Self {
        match error.kind() {
            ErrorKind::Denied => Self::Refused,
            _ => Self::Silent,
        }
    }

    fn code(self) -> &'static str {
        match self {
            Self::Refused => "refused",
            Self::Silent => "silent",
            Self::Missing => "missing",
            Self::Unreadable => "unreadable",
            Self::Large => "large",
        }
    }
}

#[acloud::data]
pub struct Wanted {
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub school: bool,
}

#[acloud::data]
pub struct Country {
    pub country: String,
}

#[derive(serde::Serialize)]
pub struct Made {
    pub calendar: Option<CalendarView>,
    pub trouble: Option<&'static str>,
}

fn stored(bytes: &[u8]) -> Result<Blob, Trouble> {
    blobs::store("calendar.ics", KIND, bytes).map_err(|_| Trouble::Silent)
}

fn fetched(address: &str) -> Result<Blob, Trouble> {
    let asked = fetch::get(address).header("Accept", "text/calendar, */*;q=0.5");
    let reply = asked.timeout(PATIENCE).send();
    let reply = reply.map_err(|error| Trouble::of(&error))?;
    if !reply.is_success() {
        return Err(Trouble::Missing);
    }
    let found = match &reply.content {
        fetch::Content::Blob(blob) => blob.clone(),
        _ => stored(&reply.bytes().map_err(|_| Trouble::Silent)?)?,
    };
    if found.size > LARGEST {
        return Err(Trouble::Large);
    }
    Ok(found)
}

struct Found {
    blob: Blob,
    index: Index,
}

impl Found {
    fn of(blob: Blob) -> Result<Self> {
        let index = Index::of(blob.reader(), &KINDS)?;
        Ok(Self { blob, index })
    }
}

fn read(source: &Source, language: &str) -> Result<Found, Trouble> {
    let blob = match source {
        Source::Web(address) => {
            if !source.is_reachable().unwrap_or(false) {
                return Err(Trouble::Refused);
            }
            fetched(address)?
        }
        Source::Days {
            country,
            region,
            has_school,
        } => stored(holidays::read(country, region, *has_school, language)?.as_bytes())?,
    };
    let found = Found::of(blob).map_err(|_| Trouble::Silent)?;
    if !found.index.is_calendar {
        return Err(Trouble::Unreadable);
    }
    Ok(found)
}

fn language() -> Result<String> {
    let known = me()?.language.unwrap_or_default();
    let short = known.split(['-', '_']).next().unwrap_or_default();
    Ok(if short.is_empty() { "en" } else { short }.to_owned())
}

fn every(source: &Source) -> i64 {
    match source {
        Source::Web(_) => WEB_EVERY,
        Source::Days { .. } => DAYS_EVERY,
    }
}

fn now() -> i64 {
    Timestamp::now().unix_seconds()
}

fn source_of(wanted: &Wanted) -> Result<Source> {
    if wanted.country.is_empty() {
        return Source::web(&wanted.address);
    }
    Source::days(&wanted.country, &wanted.region, wanted.school)
}

fn drop_body(feed: &Fed) -> Result<()> {
    if feed.body.is_empty() {
        return Ok(());
    }
    blobs::release(&feed.body)
}

fn take(feed: &Fed, found: Found, at_once: usize) -> Result<()> {
    let from = usize::try_from(feed.place).unwrap_or(0);
    let count = found.index.fitting(from, at_once, BYTES_AT_ONCE);
    let spans = found.index.spans(from, count);
    let text = ical::gathered(&found.blob, &found.index.zones, &spans)?;
    let entries = ical::readable(&text, &KINDS)?.objects;
    store::follow(feed, &ical::subscribed(entries))?;
    let next = from + count;
    if next >= found.index.len() {
        store::drop_others(feed, found.index.into_uids())?;
        drop_body(feed)?;
        return Ok(store::fed_at(&at(feed, String::new(), 0))?);
    }
    if feed.body.is_empty() {
        found.blob.keep()?;
    }
    store::fed_at(&at(feed, found.blob.id, next))?;
    jobs::TAKE_FEED.enqueue(&feed.calendar.to_string())
}

fn at(feed: &Fed, body: String, place: usize) -> Fed {
    Fed {
        body,
        place: i32::try_from(place).unwrap_or(0),
        ..feed.clone()
    }
}

fn fitting_name(wanted: &Wanted, source: &Source, given: &str) -> String {
    let known = [
        wanted.name.trim(),
        given.trim(),
        source.host().unwrap_or_default(),
    ];
    let name = known.into_iter().find(|name| !name.is_empty());
    name.unwrap_or("Calendar").chars().take(200).collect()
}

pub fn create(wanted: &Wanted) -> Result<Made> {
    calendars::check_color(&wanted.color)?;
    let source = source_of(wanted)?;
    let language = language()?;
    let found = match read(&source, &language) {
        Ok(found) => found,
        Err(trouble) => {
            return Ok(Made {
                calendar: None,
                trouble: Some(trouble.code()),
            });
        }
    };
    let made = provider::create(Details {
        name: fitting_name(wanted, &source, &found.index.name),
        description: String::new(),
        color: wanted.color.clone(),
        timezone: me()?.time_zone.unwrap_or_default(),
    })?;
    let feed = store::feed(&made.id, &source.kept(), &language, now() + every(&source))?;
    take(&feed, found, IN_A_REQUEST)?;
    let shown = calendars::list()?.into_iter().find(|one| one.id == made.id);
    Ok(Made {
        calendar: shown,
        trouble: None,
    })
}

fn renew(feed: &Fed, at_once: usize) -> Result<()> {
    let source = Source::read(&feed.address);
    match read(&source, &feed.language) {
        Ok(found) => {
            drop_body(feed)?;
            store::fed_read(feed, now() + every(&source))?;
            take(&at(feed, String::new(), 0), found, at_once)
        }
        Err(trouble) => Ok(store::fed_failed(feed, trouble.code(), now() + HOUR)?),
    }
}

pub fn read_now(calendar: &str) -> Result<()> {
    renew(&store::my_feed(calendar)?, IN_A_REQUEST)
}

pub fn read_later(calendar: &str) -> Result<()> {
    match store::feed_of(calendar)? {
        Some(feed) => renew(&feed, IN_A_JOB),
        None => Ok(()),
    }
}

pub fn take_on(calendar: &str) -> Result<()> {
    let Some(feed) = store::feed_of(calendar)?.filter(|feed| !feed.body.is_empty()) else {
        return Ok(());
    };
    take(&feed, Found::of(blobs::get(&feed.body)?)?, IN_A_JOB)
}

pub fn look() -> Result<()> {
    for calendar in store::due_feeds(now(), now() + HOUR)? {
        jobs::READ_FEED.enqueue(&calendar.to_string())?;
    }
    Ok(())
}

pub fn regions(asked: &Country) -> Result<Vec<Region>> {
    holidays::regions(&asked.country, &language()?)
        .map_err(|_| Error::new(ErrorKind::Unavailable, "no answer"))
}
