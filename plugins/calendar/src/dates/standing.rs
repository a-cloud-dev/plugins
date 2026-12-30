use acloud::prelude::*;
use chrono::Datelike;

use super::guests::{self, people};
use super::key;
use super::plan::{held, patch, rules, writable, write};
use crate::api::dates::{Attendee, Changes, Planned, Repeat, Span, Standing};
use crate::ical::model::{ParticipantKind, Weekday};
use crate::ical::{self, EventFields, EventView, RecurrenceRule};

const PLAIN: &str = "UTC";
const MIDNIGHT: &str = "T00:00:00";
const RHYTHMS: [Repeat; 5] = [
    Repeat::Never,
    Repeat::Daily,
    Repeat::Workdays,
    Repeat::Weekly,
    Repeat::Monthly,
];
const DAYS: [Weekday; 7] = [
    Weekday::Mo,
    Weekday::Tu,
    Weekday::We,
    Weekday::Th,
    Weekday::Fr,
    Weekday::Sa,
    Weekday::Su,
];

fn weekday(start: &str) -> Option<Weekday> {
    let date = chrono::NaiveDate::parse_from_str(start.get(..10)?, "%Y-%m-%d").ok()?;
    DAYS.get(date.weekday().num_days_from_monday() as usize)
        .copied()
}

fn bare(rule: &RecurrenceRule, start: &str) -> RecurrenceRule {
    let mut bare = rule.clone();
    bare.first_day_of_week = None;
    bare.interval = bare.interval.filter(|every| *every != 1);
    let is_own_day = |days: &Vec<ical::model::NDay>| {
        days.len() == 1 && days[0].nth_of_period.is_none() && Some(days[0].day) == weekday(start)
    };
    if bare.by_day.as_ref().is_some_and(is_own_day) {
        bare.by_day = None;
    }
    bare
}

fn rhythm(view: &EventView) -> Option<Repeat> {
    let found: Vec<RecurrenceRule> = view
        .recurrence_rules
        .iter()
        .map(|rule| bare(rule, &view.fields.start))
        .collect();
    RHYTHMS.into_iter().find(|repeat| rules(repeat) == found)
}

fn span(fields: &EventFields) -> Result<Span> {
    let time_zone = fields.time_zone.clone();
    let time_zone = time_zone.unwrap_or_else(|| PLAIN.to_owned());
    Ok(Span {
        start: fields.start.clone(),
        end: ical::end(&fields.start, &fields.duration, &time_zone)?,
        time_zone,
    })
}

pub fn meeting(app: &str, key: &str) -> Result<Option<Standing>> {
    let uid = key::uid(app, key)?;
    let Some((_, view)) = held(&writable()?, &uid)? else {
        return Ok(None);
    };
    let fields = &view.fields;
    let span = span(fields)?;
    let known = guests::ids(&fields.participants)?;
    let mut ids: Vec<String> = known.into_values().collect();
    ids.sort_unstable();
    let others = guests::others(&fields.participants)?;
    let repeat = rhythm(&view);
    Ok(Some(Standing {
        own_rhythm: repeat.is_none(),
        whole_day: fields.show_without_time,
        others: others
            .into_values()
            .filter(|one| one.kind != ParticipantKind::Group)
            .map(|one| Attendee {
                name: one.name,
                address: one.email,
            })
            .collect(),
        now: Planned {
            key: key.to_owned(),
            title: fields.title.clone(),
            text: fields.description.clone(),
            place: fields.location.clone(),
            time_zone: span.time_zone,
            start: span.start,
            end: span.end,
            repeat: repeat.unwrap_or(Repeat::Never),
            guests: ids,
        },
    }))
}

fn moved(fields: &mut EventFields, wanted: &Span) -> Result<()> {
    if span(fields)? == *wanted {
        return Ok(());
    }
    let is_whole = wanted.start.ends_with(MIDNIGHT) && wanted.end.ends_with(MIDNIGHT);
    fields.show_without_time &= is_whole;
    fields.duration = ical::duration(&wanted.start, &wanted.end, &wanted.time_zone)?;
    fields.start.clone_from(&wanted.start);
    if !fields.show_without_time {
        fields.time_zone = Some(wanted.time_zone.clone());
    }
    Ok(())
}

pub fn change(app: &str, key: &str, wanted: &Changes) -> Result<bool> {
    let uid = key::uid(app, key)?;
    let Some((object, view)) = held(&writable()?, &uid)? else {
        return Ok(false);
    };
    let old = &view.fields;
    let mut new = old.clone();
    let texts = [
        (&mut new.title, &wanted.title),
        (&mut new.description, &wanted.text),
        (&mut new.location, &wanted.place),
    ];
    for (field, text) in texts {
        if let Some(text) = text {
            field.clone_from(text);
        }
    }
    if let Some(span) = &wanted.when {
        moved(&mut new, span)?;
    }
    if let Some(ids) = &wanted.guests {
        new.participants = people(ids, Some(&old.participants))?;
    }
    let rules = wanted.repeat.as_ref().map(rules);
    let patch = patch(old, new);
    write(&object, &view, &patch, rules.as_deref())?;
    Ok(true)
}
