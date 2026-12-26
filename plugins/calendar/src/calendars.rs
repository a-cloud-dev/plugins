use acloud::prelude::*;

use crate::provider::{self, Calendar, Details, Role};
use crate::{settings, sharing, store};

const DEFAULT_COLOR: &str = "#1a73e8";
const COLORS: [&str; 8] = [
    "#3d9a5b", "#8a5cc6", "#d4940f", "#2e9a92", "#dc7633", "#c65a8c", "#d4544e", "#3b7bd4",
];
const LONGEST_NAME: usize = 200;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Rights {
    pub may_read_free_busy: bool,
    pub may_read_items: bool,
    pub may_write_all: bool,
    pub may_write_own: bool,
    pub may_update_private: bool,
    #[serde(rename = "mayRSVP")]
    pub may_rsvp: bool,
    pub may_admin: bool,
    pub may_delete: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct CalendarView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub kind: String,
    pub rights: Rights,
    pub is_default: bool,
    pub is_visible: bool,
    pub owner: Option<String>,
    pub leavable: bool,
    pub time_zone: Option<String>,
    pub feed: Option<FeedView>,
}

#[acloud::data]
pub struct FeedView {
    pub address: String,
    pub failed: String,
    pub read: i64,
}

#[acloud::data]
pub struct Wanted {
    pub name: String,
    pub color: String,
}

fn rights(found: &Calendar) -> Rights {
    let role = found.role;
    let writes = found.can_write();
    let reads = role > Role::Busy;
    Rights {
        may_read_free_busy: true,
        may_read_items: reads,
        may_write_all: writes,
        may_write_own: writes,
        may_update_private: role == Role::Owner && !found.is_fed,
        may_rsvp: role == Role::Owner && !found.is_fed,
        may_admin: role >= Role::Manage,
        may_delete: role == Role::Owner,
    }
}

fn is_color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|rest| rest.len() == 6 && rest.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn colour(details: &Details) -> String {
    let short = details.color.get(..7).filter(|color| is_color(color));
    short.unwrap_or(DEFAULT_COLOR).to_owned()
}

fn view(found: Calendar, hidden: &[String]) -> CalendarView {
    let is_mine = found.role == Role::Owner;
    let color = colour(&found.details);
    CalendarView {
        name: if is_mine {
            found.details.name.clone()
        } else {
            format!("{} ({})", found.details.name, found.owner_name)
        },
        color,
        kind: if is_mine { "personal" } else { "person" }.to_owned(),
        rights: rights(&found),
        is_default: is_mine && found.is_default,
        is_visible: !hidden.contains(&found.id),
        owner: (!is_mine).then_some(found.owner),
        leavable: !is_mine,
        feed: None,
        time_zone: Some(found.details.timezone).filter(|zone| !zone.is_empty()),
        id: found.id,
    }
}

pub fn held() -> Result<Vec<Calendar>> {
    provider::calendars()
}

pub fn one(id: &str) -> Result<Calendar> {
    held()?
        .into_iter()
        .find(|found| found.id == id)
        .ok_or_else(Error::not_found)
}

pub fn list() -> Result<Vec<CalendarView>> {
    let hidden = settings::mine()?.hidden;
    let shown = held()?.into_iter().map(|found| view(found, &hidden));
    let mut shown = told_apart(shown.collect());
    add_feeds(&mut shown)?;
    Ok(shown)
}

fn add_feeds(shown: &mut [CalendarView]) -> Result<()> {
    let own = shown.iter().filter(|one| one.owner.is_none());
    let feeds = store::feeds(own.filter_map(|one| one.id.parse().ok()).collect())?;
    for feed in feeds {
        let id = feed.calendar.to_string();
        if let Some(found) = shown.iter_mut().find(|one| one.id == id) {
            found.feed = Some(FeedView {
                address: feed.address,
                failed: feed.failed,
                read: feed.read,
            });
        }
    }
    Ok(())
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct OfferView {
    pub id: String,
    pub name: String,
    pub owner: String,
    pub color: String,
    pub is_listed: bool,
}

pub fn offers() -> Result<Vec<OfferView>> {
    let found = provider::offers()?;
    Ok(found
        .into_iter()
        .map(|offer| OfferView {
            name: offer.calendar.details.name.clone(),
            owner: offer.calendar.owner_name.clone(),
            is_listed: offer.is_listed,
            color: colour(&offer.calendar.details),
            id: offer.calendar.id,
        })
        .collect())
}

fn told_apart(calendars: Vec<CalendarView>) -> Vec<CalendarView> {
    let mut taken: Vec<String> = calendars
        .iter()
        .filter(|found| !found.leavable)
        .map(|found| found.color.clone())
        .collect();
    let mut told = Vec::with_capacity(calendars.len());
    for found in calendars {
        let is_clash = found.leavable && taken.contains(&found.color);
        let free = COLORS
            .iter()
            .find(|color| is_clash && !is_in(&taken, color));
        let color = free.map_or(found.color.clone(), |color| (*color).to_owned());
        taken.push(color.clone());
        told.push(CalendarView { color, ..found });
    }
    told
}

fn is_in(taken: &[String], color: &str) -> bool {
    taken.iter().any(|one| one.eq_ignore_ascii_case(color))
}

fn check(wanted: &Wanted) -> Result<()> {
    let name = wanted.name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_NAME {
        return Err(Error::invalid("a calendar needs a name"));
    }
    check_color(&wanted.color)
}

pub fn check_color(color: &str) -> Result<()> {
    if is_color(color) {
        return Ok(());
    }
    Err(Error::invalid("unknown colour"))
}

pub fn create(wanted: &Wanted) -> Result<CalendarView> {
    check(wanted)?;
    let made = provider::create(Details {
        name: wanted.name.trim().to_owned(),
        description: String::new(),
        color: wanted.color.clone(),
        timezone: me()?.time_zone.unwrap_or_default(),
    })?;
    Ok(view(made, &[]))
}

pub fn update(id: &str, wanted: &Wanted) -> Result<CalendarView> {
    check(wanted)?;
    let found = one(id)?;
    let shown = list()?.into_iter().find(|shown| shown.id == id);
    let is_shown_name = shown.as_ref().is_some_and(|one| one.name == wanted.name);
    let is_shown_color = shown.is_some_and(|one| one.color == wanted.color);
    let saved = provider::update(
        id,
        Details {
            name: if is_shown_name {
                found.details.name
            } else {
                wanted.name.trim().to_owned()
            },
            color: if is_shown_color {
                found.details.color
            } else {
                wanted.color.clone()
            },
            description: found.details.description,
            timezone: found.details.timezone,
        },
    )?;
    Ok(view(saved, &settings::mine()?.hidden))
}

pub fn delete(id: &str) -> Result<()> {
    let shares = if one(id)?.role == Role::Owner {
        sharing::list(id)?
    } else {
        Vec::new()
    };
    if let Some(feed) = store::feed_of(id)?.filter(|feed| !feed.body.is_empty()) {
        acloud::blobs::release(&feed.body)?;
    }
    provider::delete(id)?;
    shares.iter().try_for_each(sharing::tell)
}
