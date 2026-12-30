use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::prelude::*;

use crate::api::dates::{Planned, Repeat};
use crate::around;
use crate::dates::guests;
use crate::dates::plan;
use crate::events::edit::{self, Create};
use crate::ical::EventFields;
use crate::ical::model::{AlertOffset, Link, LinkKind, ParticipantRole};
use crate::ical::{self, About, Wish};
use crate::{files, settings, tasks};

pub const APPS: &str = "/apps/";

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct BegunEvent {
    pub calendar_id: String,
    pub title: String,
    pub is_all_day: bool,
    pub start_date: String,
    pub start_time: String,
    pub end_date: String,
    pub end_time: String,
    pub time_zone: String,
    pub place: String,
    pub text: String,
    pub guests: Vec<String>,
    pub files: Vec<String>,
    pub about: Option<About>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct BegunTask {
    pub calendar_id: String,
    pub uid: String,
    pub title: String,
    pub text: String,
    pub due_date: String,
    pub due_time: String,
    pub time_zone: String,
    pub about: Option<About>,
}

fn way_back(about: Option<&About>) -> Option<&About> {
    about.filter(|about| about.to.starts_with(APPS))
}

fn linked(wanted: &BegunEvent) -> Result<BTreeMap<String, Link>> {
    let mut links = wanted
        .files
        .iter()
        .map(|id| files::handed(id))
        .collect::<Result<Vec<_>>>()?;
    links.extend(way_back(wanted.about.as_ref()).map(|about| Link {
        href: about.to.clone(),
        kind: LinkKind::Other,
        title: about.title.replace(['"', '\r', '\n'], " "),
        rel: None,
        content_type: None,
    }));
    Ok(links
        .into_iter()
        .map(|link| (link.href.clone(), link))
        .collect())
}

fn whole_days(fields: &mut EventFields, wanted: &BegunEvent) -> Result<()> {
    let midnight = |date: &str| ical::instant_in(&format!("{date}T00:00:00"), &wanted.time_zone);
    let seconds = midnight(&wanted.end_date)? - midnight(&wanted.start_date)?;
    fields.duration = format!("P{}D", ((seconds + 3600) / 86_400 + 1).max(1));
    fields.show_without_time = true;
    fields.time_zone = None;
    Ok(())
}

fn invite(fields: &mut EventFields, mails: &[String]) -> Result<()> {
    if mails.is_empty() {
        return Ok(());
    }
    let mine = crate::provider::my_addresses()?;
    let mine = mine.first().ok_or_else(Error::not_found)?;
    let all = &mut fields.participants;
    guests::invite(all, mine, ParticipantRole::Owner);
    for address in mails {
        guests::invite(all, address, ParticipantRole::Attendee);
    }
    Ok(())
}

pub fn event(wanted: &BegunEvent) -> Result<String> {
    let at = |date: &str, time: &str| match wanted.is_all_day {
        true => format!("{date}T00:00:00"),
        false => format!("{date}T{time}:00"),
    };
    let start = at(&wanted.start_date, &wanted.start_time);
    let (mails, ids): (Vec<_>, Vec<_>) = wanted
        .guests
        .iter()
        .cloned()
        .partition(|one| one.contains('@'));
    let end = match wanted.is_all_day {
        true => format!("{}T23:59:59", wanted.end_date),
        false => at(&wanted.end_date, &wanted.end_time),
    };
    let mut fields = plan::fields(
        &Planned {
            key: String::new(),
            title: wanted.title.clone(),
            text: wanted.text.clone(),
            place: wanted.place.clone(),
            time_zone: wanted.time_zone.clone(),
            start: start.clone(),
            end,
            repeat: Repeat::Never,
            guests: ids,
        },
        None,
    )?;
    if wanted.is_all_day {
        whole_days(&mut fields, wanted)?;
    }
    invite(&mut fields, &mails)?;
    fields.links = linked(wanted)?;
    let reminders = settings::mine()?.reminders_for(&wanted.calendar_id);
    let minutes = match wanted.is_all_day {
        true => Vec::new(),
        false => reminders.timed,
    };
    fields.alerts = minutes
        .into_iter()
        .map(|minutes_before| AlertOffset { minutes_before })
        .collect();
    let uid = edit::new_uid();
    let at = Timestamp::from_unix_seconds(ical::instant_in(&start, &wanted.time_zone)?);
    edit::create_as(
        uid.clone(),
        &Create {
            calendar_id: wanted.calendar_id.clone(),
            fields,
            recurrence_rules: Vec::new(),
        },
    )?;
    Ok(around::path(&uid, at))
}

pub fn task(wanted: &BegunTask) -> Result<String> {
    let due = (!wanted.due_date.is_empty()).then(|| match wanted.due_time.is_empty() {
        true => ical::Due {
            at: wanted.due_date.clone(),
            time_zone: None,
        },
        false => ical::Due {
            at: format!("{}T{}:00", wanted.due_date, wanted.due_time),
            time_zone: Some(wanted.time_zone.clone()),
        },
    });
    tasks::create(&tasks::Asked {
        etag: None,
        calendar_id: wanted.calendar_id.clone(),
        uid: wanted.uid.clone(),
        move_to: None,
        parent: None,
        wish: Wish {
            title: Some(wanted.title.clone()),
            text: Some(wanted.text.clone()),
            due: Some(due),
            about: way_back(wanted.about.as_ref()).cloned(),
            ..Wish::default()
        },
    })?;
    Ok(around::task_path(&wanted.uid))
}
