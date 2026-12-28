use std::collections::HashSet;

use acloud::http::Json;
use acloud::notifications::Notification;
use acloud::prelude::*;

use super::filters::{self, FilterView};
use super::run;
use crate::access::{self, Level, Visible};
use crate::tables::{FilterSubscription, NewFilterSubscription, Project, SavedFilter};
use crate::work::jobs;
use crate::zone::{self, Clock};
use crate::{dates, fail, names, secrecy};

const DAYS: i32 = 7;
const REMEMBERED: usize = 10_000;

#[acloud::data]
pub struct Subscribed {
    pub days: Vec<i32>,
}

#[acloud::data]
pub struct Sending {
    pub subscription: i64,
}

pub fn mine() -> Result<Vec<FilterSubscription>> {
    FilterSubscription::query()
        .filter(FilterSubscription::USER_ID.eq(access::person()))
        .all()
}

pub fn learn(query: &str) -> Result<()> {
    let visible = Visible::load()?;
    names::learning(|| run::every(query, &visible)).map(drop)
}

pub fn choose(id: i64, wanted: &Subscribed) -> Result<FilterView> {
    let Some(filter) = filters::open(id)? else {
        return Err(fail::not_found());
    };
    let mut days = wanted.days.clone();
    days.sort_unstable();
    days.dedup();
    if days.iter().any(|day| !(0..DAYS).contains(day)) {
        return Err(fail::invalid(
            "Choose days of the week.",
            "Bitte Wochentage wählen.",
        ));
    }
    let held = mine()?.into_iter().find(|held| held.filter_id == id);
    match (held, days.is_empty()) {
        (Some(held), true) => FilterSubscription::delete(held.id)?,
        (Some(mut held), false) => {
            held.days = Json(days);
            held.update()?;
        }
        (None, true) => {}
        (None, false) => {
            learn(&filter.query)?;
            FilterSubscription::insert(NewFilterSubscription {
                filter_id: id,
                user_id: access::person(),
                days: Json(days),
                known: Json(Vec::new()),
                sent_on: None,
            })?;
        }
    }
    filters::open(id)?.ok_or_else(fail::not_found)
}

fn is_wanted(held: &FilterSubscription, clock: Clock) -> bool {
    clock.is_morning()
        && held.days.0.contains(&dates::weekday(clock.local()))
        && held.sent_on.as_ref() != Some(&clock.date())
}

pub fn send_all() -> Result<()> {
    let all = FilterSubscription::query().order_by("id").all()?;
    let people: Vec<&str> = all.iter().map(|held| held.user_id.as_str()).collect();
    let clocks = zone::of_people(&people)?;
    all.iter()
        .zip(clocks)
        .filter(|(held, clock)| is_wanted(held, *clock))
        .try_for_each(|(held, _)| {
            let subscription = held.id.get();
            jobs::SEND_FILTER.enqueue(&Sending { subscription })
        })
}

fn level_of(project: i64, person: &str) -> Result<Option<Level>> {
    if !access::may(project, person, Level::Viewer)? {
        return Ok(None);
    }
    for level in [Level::Admin, Level::Member] {
        if access::may(project, person, level)? {
            return Ok(Some(level));
        }
    }
    Ok(Some(Level::Viewer))
}

fn sight_of(person: &str) -> Result<Visible> {
    let mut levels = Vec::new();
    for project in Project::query().order_by("id").all()? {
        let id = project.id.get();
        if let Some(level) = level_of(id, person)? {
            levels.push((id, level));
        }
    }
    let ids: Vec<i64> = levels.iter().map(|(id, _)| *id).collect();
    Ok(Visible {
        open: secrecy::open(&levels, &ids)?,
        ids,
        levels,
    })
}

fn hits(query: &str, person: &str) -> Result<Option<Vec<i64>>> {
    match access::acting_as(person, || run::every(query, &sight_of(person)?)) {
        Ok(ids) => Ok(Some(ids)),
        Err(error) if error.kind().status() < 500 => Ok(None),
        Err(error) => Err(error),
    }
}

fn tell(filter: &SavedFilter, person: &str, total: usize, fresh: usize) -> Result<()> {
    let kind = if fresh == 0 { "filter" } else { "filter_new" };
    Notification::new(kind, &filter.resource(), format!("/filters/{}", filter.id))
        .argument("filter", filter.name.clone())
        .argument("count", total.to_string())
        .argument("fresh", fresh.to_string())
        .send(&[person.to_owned()])?;
    Ok(())
}

pub fn send(sending: &Sending) -> Result<()> {
    let Some(mut held) = FilterSubscription::find(Id::from(sending.subscription))? else {
        return Ok(());
    };
    let Some(filter) = SavedFilter::find(Id::from(held.filter_id))? else {
        return Ok(());
    };
    let person = held.user_id.clone();
    let clock = zone::of(&person)?;
    let today = clock.date();
    if held.sent_on.as_ref() == Some(&today) {
        return Ok(());
    }
    let seeing = filter
        .resource()
        .who_may("view", std::slice::from_ref(&person))?;
    if seeing.is_empty() {
        return FilterSubscription::delete(held.id);
    }
    let Some(found) = zone::within(clock, || hits(&filter.query, &person))? else {
        return Ok(());
    };
    let total = found.len();
    let known: HashSet<i64> = held.known.0.iter().copied().collect();
    let is_countable = held.sent_on.is_some() && total <= REMEMBERED;
    let fresh = match is_countable {
        true => found.iter().filter(|id| !known.contains(id)).count(),
        false => 0,
    };
    held.known = Json(found.into_iter().take(REMEMBERED).collect());
    held.sent_on = Some(today);
    held.update()?;
    if total == 0 {
        return Ok(());
    }
    tell(&filter, &person, total, fresh)
}
