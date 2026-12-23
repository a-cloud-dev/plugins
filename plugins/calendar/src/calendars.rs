use acloud::collections::{self, Collection, Details, Kind, Role};
use acloud::prelude::*;

use crate::settings;

const EVENTS: &str = "VEVENT";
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
    let shown = held()?.into_iter().map(|found| view(found, &hidden));
    Ok(told_apart(shown.collect()))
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
    let shown = list()?.into_iter().find(|shown| shown.id == id);
    let is_shown_name = shown.as_ref().is_some_and(|one| one.name == wanted.name);
    let is_shown_color = shown.is_some_and(|one| one.color == wanted.color);
    let saved = collections::update(
        id,
        &Details {
            name: if is_shown_name {
                found.name
            } else {
                wanted.name.trim().to_owned()
            },
            color: if is_shown_color {
                found.color
            } else {
                wanted.color.clone()
            },
            description: found.description,
            timezone: found.timezone,
        },
    )?;
    Ok(view(saved, &settings::mine()?.hidden))
}
