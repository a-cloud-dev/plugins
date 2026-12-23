use acloud::collections::{self, Collection, Details, Kind, Role};
use acloud::prelude::*;

use crate::settings;

const EVENTS: &str = "VEVENT";
const DEFAULT_COLOR: &str = "#1a73e8";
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
}

#[acloud::data]
pub struct Wanted {
    pub name: String,
    pub color: String,
}

fn rights(role: Role) -> Rights {
    let reads = role > Role::Busy;
    Rights {
        may_read_free_busy: true,
        may_read_items: reads,
        may_write_all: role.can_write(),
        may_write_own: role.can_write(),
        may_update_private: role == Role::Owner,
        may_rsvp: role == Role::Owner,
        may_admin: role >= Role::Manage,
        may_delete: role == Role::Owner,
    }
}

fn is_color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|rest| rest.len() == 6 && rest.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn view(found: Collection, hidden: &[String]) -> CalendarView {
    let is_mine = found.role == Role::Owner;
    let color = found
        .color
        .get(..7)
        .filter(|color| is_color(color))
        .unwrap_or(DEFAULT_COLOR);
    CalendarView {
        name: if is_mine {
            found.name.clone()
        } else {
            format!("{} ({})", found.name, found.owner_name)
        },
        color: color.to_owned(),
        kind: if is_mine { "personal" } else { "person" }.to_owned(),
        rights: rights(found.role),
        is_default: is_mine && found.is_default,
        is_visible: !hidden.contains(&found.id),
        owner: (!is_mine).then_some(found.owner),
        leavable: !is_mine,
        time_zone: Some(found.timezone).filter(|zone| !zone.is_empty()),
        id: found.id,
    }
}

pub fn held() -> Result<Vec<Collection>> {
    let takes_events = |found: &Collection| {
        found.components.is_empty() || found.components.iter().any(|name| name == EVENTS)
    };
    Ok(collections::all(Kind::Calendar)?
        .into_iter()
        .filter(takes_events)
        .collect())
}

pub fn one(id: &str) -> Result<Collection> {
    held()?
        .into_iter()
        .find(|found| found.id == id)
        .ok_or_else(Error::not_found)
}

pub fn list() -> Result<Vec<CalendarView>> {
    let hidden = settings::mine()?.hidden;
    Ok(held()?
        .into_iter()
        .map(|found| view(found, &hidden))
        .collect())
}

fn check(wanted: &Wanted) -> Result<()> {
    let name = wanted.name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_NAME {
        return Err(Error::invalid("a calendar needs a name"));
    }
    if !is_color(&wanted.color) {
        return Err(Error::invalid("unknown colour"));
    }
    Ok(())
}

pub fn create(wanted: &Wanted) -> Result<CalendarView> {
    check(wanted)?;
    let made = collections::create(
        Kind::Calendar,
        &Details {
            name: wanted.name.trim().to_owned(),
            description: String::new(),
            color: wanted.color.clone(),
            timezone: me()?.time_zone.unwrap_or_default(),
        },
    )?;
    Ok(view(made, &[]))
}

pub fn update(id: &str, wanted: &Wanted) -> Result<CalendarView> {
    check(wanted)?;
    let found = one(id)?;
    let saved = collections::update(
        id,
        &Details {
            name: wanted.name.trim().to_owned(),
            color: wanted.color.clone(),
            description: found.description,
            timezone: found.timezone,
        },
    )?;
    Ok(view(saved, &settings::mine()?.hidden))
}
