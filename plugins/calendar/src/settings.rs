use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use acloud::prelude::*;

use crate::ical;
use crate::tables::Preference;

const VIEWS: [&str; 7] = [
    "day", "4days", "week", "workweek", "month", "year", "agenda",
];
const PHONE_VIEWS: [&str; 5] = ["day", "3days", "week", "month", "agenda"];
const HOURS: [&str; 3] = ["auto", "12", "24"];
const DAY_MINUTES: u16 = 1440;
const DEFAULT_REMINDER: i32 = 30;
const REMINDER_SPAN: RangeInclusive<i32> = -DAY_REMINDER..=40_320;
const DAY_REMINDER: i32 = 1440;
const MOST_REMINDERS: usize = 5;
const MOST_CLOCKS: usize = 10;
const MOST_SPANS: usize = 21;
const EVENT_MINUTES: [u16; 9] = [10, 15, 20, 30, 45, 60, 90, 120, 180];
const HOUR_HEIGHTS: RangeInclusive<u16> = 24..=120;
const LONGEST_FOLDER: usize = 40;
const LONGEST_NOTE: usize = 500;
const MOST_HIDDEN: usize = 200;

#[acloud::data]
#[derive(Clone)]
pub struct WorkSpan {
    pub day: u8,
    pub start: u16,
    pub end: u16,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct Reminders {
    pub timed: Vec<i32>,
    pub all_day: Vec<i32>,
}

impl Reminders {
    fn is_fitting(&self) -> bool {
        [&self.timed, &self.all_day]
            .iter()
            .all(|list| list.len() <= MOST_REMINDERS && list.iter().all(is_reminder))
    }

    pub fn at(&self, is_whole_day: bool) -> &[i32] {
        if is_whole_day {
            &self.all_day
        } else {
            &self.timed
        }
    }
}

#[acloud::data]
#[derive(Clone)]
pub struct Declining {
    pub zone: String,
    pub note: String,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub week_start: u8,
    pub show_weekends: bool,
    pub show_week_numbers: bool,
    pub work: Vec<WorkSpan>,
    pub declining: Option<Declining>,
    pub second_zone: Option<String>,
    pub clocks: Vec<String>,
    pub default_reminder: Option<i32>,
    pub reminders: BTreeMap<String, Reminders>,
    pub event_minutes: u16,
    pub quick_meetings: bool,
    pub hour_height: u16,
    pub default_view: String,
    pub phone_view: String,
    pub clock: String,
    pub task_lists: Vec<String>,
    pub task_by_date: Vec<String>,
    pub file_folder: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            week_start: 1,
            show_weekends: true,
            show_week_numbers: true,
            work: (1..=5)
                .map(|day| WorkSpan {
                    day,
                    start: 540,
                    end: 1020,
                })
                .collect(),
            declining: None,
            second_zone: None,
            clocks: Vec::new(),
            default_reminder: Some(DEFAULT_REMINDER),
            reminders: BTreeMap::new(),
            event_minutes: 60,
            quick_meetings: false,
            hour_height: 48,
            default_view: "week".to_owned(),
            phone_view: "3days".to_owned(),
            clock: "auto".to_owned(),
            task_lists: Vec::new(),
            task_by_date: Vec::new(),
            file_folder: String::new(),
        }
    }
}

fn is_weekday(day: &u8) -> bool {
    (1..=7).contains(day)
}

fn is_reminder(minutes: &i32) -> bool {
    REMINDER_SPAN.contains(minutes)
}

fn is_work(spans: &[WorkSpan]) -> bool {
    let fits =
        |span: &WorkSpan| is_weekday(&span.day) && span.start < span.end && span.end <= DAY_MINUTES;
    let overlaps = |at: usize, span: &WorkSpan| {
        spans
            .iter()
            .skip(at + 1)
            .any(|other| other.day == span.day && other.start < span.end && span.start < other.end)
    };
    spans.len() <= MOST_SPANS
        && spans
            .iter()
            .enumerate()
            .all(|(at, span)| fits(span) && !overlaps(at, span))
}

impl Settings {
    fn check(&self) -> Result<()> {
        let refused = |reason: &str| Err(Error::invalid(reason));
        if !is_weekday(&self.week_start) {
            return refused("weekdays go from 1 for Monday to 7 for Sunday");
        }
        if !is_work(&self.work) {
            return refused("the working day must end after it starts");
        }
        if !self.default_reminder.iter().all(is_reminder)
            || self.reminders.len() > MOST_HIDDEN
            || !self.reminders.values().all(Reminders::is_fitting)
        {
            return refused("a reminder comes at most four weeks before");
        }
        if !EVENT_MINUTES.contains(&self.event_minutes) || self.clocks.len() > MOST_CLOCKS {
            return refused("unknown length or too many clocks");
        }
        if !HOUR_HEIGHTS.contains(&self.hour_height) {
            return refused("an hour is between 24 and 120 high");
        }
        if let Some(declining) = &self.declining {
            if declining.note.chars().count() > LONGEST_NOTE {
                return refused("the message is too long");
            }
            ical::check_zone(Some(&declining.zone))?;
        }
        self.clocks
            .iter()
            .try_for_each(|zone| ical::check_zone(Some(zone)))?;
        if !VIEWS.contains(&self.default_view.as_str())
            || !PHONE_VIEWS.contains(&self.phone_view.as_str())
            || !HOURS.contains(&self.clock.as_str())
        {
            return refused("unknown view or clock");
        }
        if self.file_folder.len() > LONGEST_FOLDER {
            return refused("unknown folder");
        }
        if self.task_lists.len().max(self.task_by_date.len()) > MOST_HIDDEN {
            return refused("too many lists");
        }
        ical::check_zone(self.second_zone.as_deref())
    }
}

pub struct Mine {
    pub settings: Settings,
    pub hidden: Vec<String>,
}

impl Mine {
    pub fn reminders_for(&self, calendar: &str) -> Reminders {
        let own = self.settings.reminders.get(calendar);
        own.cloned().unwrap_or_else(|| Reminders {
            timed: self.settings.default_reminder.into_iter().collect(),
            all_day: Vec::new(),
        })
    }
}

pub fn mine() -> Result<Mine> {
    of(&me()?.id)
}

pub fn of(person: &str) -> Result<Mine> {
    let row = Preference::query()
        .filter(Preference::PERSON.eq(person.to_owned()))
        .first()?;
    Ok(row.map_or_else(
        || Mine {
            settings: Settings::default(),
            hidden: Vec::new(),
        },
        |found| Mine {
            settings: found.settings.0,
            hidden: found.hidden.0,
        },
    ))
}

pub struct Hours {
    pub person: String,
    pub work: Vec<WorkSpan>,
    pub declining: Declining,
}

pub fn declining(people: &[String]) -> Result<Vec<Hours>> {
    if people.is_empty() {
        return Ok(Vec::new());
    }
    let rows = Preference::query()
        .filter(Preference::PERSON.is_in(people.iter().cloned()))
        .all()?;
    let hours = |row: Preference| {
        let Settings {
            work, declining, ..
        } = row.settings.0;
        let declining = declining.filter(|_| !work.is_empty())?;
        Some(Hours {
            person: row.person,
            work,
            declining,
        })
    };
    Ok(rows.into_iter().filter_map(hours).collect())
}

const HELD: &str = r#"INSERT INTO "preference" ("person", "settings", "hidden") VALUES ($1, $2, $3)
ON CONFLICT ("person") DO UPDATE SET "person" = excluded."person"
RETURNING "settings", "hidden""#;

fn change(with: impl FnOnce(Mine) -> Result<Mine>) -> Result<()> {
    let person = me()?.id;
    let held: Option<(Json<Settings>, Json<Vec<String>>)> = acloud::db::statement(HELD)
        .bind(person.clone())
        .bind(Json(Settings::default()))
        .bind(Json(Vec::<String>::new()))
        .one()?;
    let (settings, hidden) = held.ok_or_else(|| Error::invalid("no settings"))?;
    let next = with(Mine {
        settings: settings.0,
        hidden: hidden.0,
    })?;
    acloud::db::statement(
        r#"UPDATE "preference" SET "settings" = $2, "hidden" = $3 WHERE "person" = $1"#,
    )
    .bind(person)
    .bind(Json(next.settings))
    .bind(Json(next.hidden))
    .execute()
    .map(drop)
}

pub fn save(settings: Settings) -> Result<Settings> {
    settings.check()?;
    let wanted = settings.clone();
    change(|held| {
        Ok(Mine {
            settings: wanted,
            ..held
        })
    })?;
    Ok(settings)
}

pub fn show(calendar: &str, is_shown: bool) -> Result<()> {
    change(|held| {
        let others = held.hidden.into_iter().filter(|id| id != calendar);
        let hidden: Vec<String> = others
            .chain((!is_shown).then(|| calendar.to_owned()))
            .collect();
        if hidden.len() > MOST_HIDDEN {
            return Err(Error::invalid("too many hidden calendars"));
        }
        Ok(Mine { hidden, ..held })
    })
}
