use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::prelude::*;
use chrono::{DateTime, Datelike, NaiveDate, NaiveTime};

use super::address::{People, key_of};
use super::read::{events_mut, head};
use crate::ical::spans::{Series, Window, touches};
use crate::ical::tree::Node;
use crate::ical::{self, Word};
use crate::settings::{self, Hours};

const AHEAD: i64 = 400 * 86_400;
const MOST_DATES: usize = 500;
const DAYS: usize = 8;
const OPEN: &str = "NEEDS-ACTION";

fn at(zone: &chrono_tz::Tz, day: NaiveDate, minutes: u16) -> Option<i64> {
    let midnight = day.and_time(NaiveTime::MIN);
    let local = midnight.checked_add_signed(chrono::Duration::minutes(i64::from(minutes)))?;
    Some(ical::instant(zone, local))
}

fn is_at_work(hours: &Hours, zone: &chrono_tz::Tz, meeting: Window) -> bool {
    let Some(start) = DateTime::from_timestamp(meeting.0, 0) else {
        return true;
    };
    let first = start.with_timezone(zone).date_naive();
    first.iter_days().take(DAYS).any(|day| {
        let today = u8::try_from(day.weekday().number_from_monday()).unwrap_or_default();
        let spans = hours.work.iter().filter(|span| span.day == today);
        spans
            .filter_map(|span| at(zone, day, span.start).zip(at(zone, day, span.end)))
            .any(|span| touches(meeting, span))
    })
}

fn is_outside(hours: &Hours, meetings: &[Window]) -> bool {
    let Some(zone) = ical::zone(&hours.declining.zone) else {
        return false;
    };
    let is_at_work = |meeting: &Window| is_at_work(hours, &zone, *meeting);
    !meetings.is_empty() && !meetings.iter().any(is_at_work)
}

fn to_come(root: &Node) -> Result<Vec<Window>> {
    let is_whole_day = head(root)
        .and_then(|event| event.get("DTSTART"))
        .is_none_or(|start| !start.value.contains('T'));
    if is_whole_day {
        return Ok(Vec::new());
    }
    let now = Timestamp::now().unix_seconds();
    let series = Series::of(root, "VEVENT")?;
    Ok(series.between((now, now + AHEAD), MOST_DATES))
}

fn decline(root: &mut Node, words: &BTreeMap<&str, Word>) -> Vec<String> {
    let mut done = Vec::new();
    for event in events_mut(root) {
        event.map_props(|prop| {
            let key = key_of(&prop.value).filter(|_| prop.name == "ATTENDEE")?;
            let word = words.get(key.as_str())?;
            if !matches!(prop.param("PARTSTAT"), None | Some(OPEN)) {
                return None;
            }
            let prop = prop.clone().with_param("PARTSTAT", "DECLINED");
            done.push(key);
            Some(word.beside(prop.without_param("RSVP")))
        });
    }
    done
}

pub fn decline_outside(root: &mut Node, asked: &[&str], people: &People) -> Result<Vec<String>> {
    let known = asked
        .iter()
        .filter_map(|key| Some((*key, people.find(key)?.id.clone())));
    let known: Vec<(&str, String)> = known.collect();
    let ids: Vec<String> = known.iter().map(|(_, id)| id.clone()).collect();
    let hours = settings::declining(&ids)?;
    if hours.is_empty() {
        return Ok(Vec::new());
    }
    let meetings = to_come(root)?;
    let words = known.iter().filter_map(|(key, id)| {
        let own = hours.iter().find(|one| one.person == *id)?;
        let word = Word::new(&own.declining.note, None);
        is_outside(own, &meetings).then_some((*key, word))
    });
    let words: BTreeMap<&str, Word> = words.collect();
    Ok(decline(root, &words))
}
