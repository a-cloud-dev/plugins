use acloud::prelude::*;

use crate::ical;
use crate::tables::{NewPreference, Preference};

const VIEWS: [&str; 7] = [
    "day", "4days", "week", "workweek", "month", "year", "agenda",
];
const DAY_MINUTES: u16 = 1440;
const DEFAULT_REMINDER: u32 = 30;
const LONGEST_REMINDER: u32 = 40_320;
const MOST_HIDDEN: usize = 200;

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub week_start: u8,
    pub show_weekends: bool,
    pub show_week_numbers: bool,
    pub work_start: u16,
    pub work_end: u16,
    pub work_days: Vec<u8>,
    pub second_zone: Option<String>,
    pub default_reminder: Option<u32>,
    pub default_view: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            week_start: 1,
            show_weekends: true,
            show_week_numbers: true,
            work_start: 540,
            work_end: 1020,
            work_days: vec![1, 2, 3, 4, 5],
            second_zone: None,
            default_reminder: Some(DEFAULT_REMINDER),
            default_view: "week".to_owned(),
        }
    }
}

fn is_weekday(day: &u8) -> bool {
    (1..=7).contains(day)
}

impl Settings {
    fn check(&self) -> Result<()> {
        let refused = |reason: &str| Err(Error::invalid(reason));
        if !is_weekday(&self.week_start) || !self.work_days.iter().all(is_weekday) {
            return refused("weekdays go from 1 for Monday to 7 for Sunday");
        }
        if self.work_start >= self.work_end || self.work_end > DAY_MINUTES {
            return refused("the working day must end after it starts");
        }
        if self
            .default_reminder
            .is_some_and(|minutes| minutes > LONGEST_REMINDER)
        {
            return refused("a reminder comes at most four weeks before");
        }
        if !VIEWS.contains(&self.default_view.as_str()) {
            return refused("unknown view");
        }
        ical::check_zone(self.second_zone.as_deref())
    }
}

pub struct Mine {
    pub settings: Settings,
    pub hidden: Vec<String>,
}

fn row() -> Result<Option<Preference>> {
    Preference::query()
        .filter(Preference::PERSON.eq(me()?.id))
        .first()
}

pub fn mine() -> Result<Mine> {
    Ok(row()?.map_or_else(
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

fn store(mine: Mine) -> Result<()> {
    let (settings, hidden) = (Json(mine.settings), Json(mine.hidden));
    match row()? {
        Some(found) => Preference {
            settings,
            hidden,
            ..found
        }
        .update()
        .map(drop),
        None => Preference::insert(NewPreference {
            person: me()?.id,
            settings,
            hidden,
        })
        .map(drop),
    }
}

pub fn save(settings: Settings) -> Result<Settings> {
    settings.check()?;
    store(Mine {
        settings: settings.clone(),
        hidden: mine()?.hidden,
    })?;
    Ok(settings)
}

pub fn show(calendar: &str, is_shown: bool) -> Result<()> {
    let held = mine()?;
    let others = held.hidden.into_iter().filter(|id| id != calendar);
    let hidden: Vec<String> = others
        .chain((!is_shown).then(|| calendar.to_owned()))
        .collect();
    if hidden.len() > MOST_HIDDEN {
        return Err(Error::invalid("too many hidden calendars"));
    }
    store(Mine { hidden, ..held })
}
