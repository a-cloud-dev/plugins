use acloud::http::Json;
use acloud::prelude::*;

use crate::dates::{self, DAY};
use crate::fail;
use crate::tables::Project;

const MOST_DATES: usize = 200;

#[acloud::data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct DaysOff {
    pub weekdays: Vec<i64>,
    pub dates: Vec<String>,
}

impl DaysOff {
    pub fn of(project: &Project) -> Self {
        project
            .days_off
            .as_ref()
            .map(|held| held.0.clone())
            .unwrap_or_default()
    }

    pub fn checked(mut self) -> Result<Json<Self>> {
        self.weekdays.sort_unstable();
        self.weekdays.dedup();
        self.dates.sort_unstable();
        self.dates.dedup();
        let week_fits =
            self.weekdays.len() < 7 && self.weekdays.iter().all(|day| (0..7).contains(day));
        let dates_fit = self.dates.len() <= MOST_DATES
            && self
                .dates
                .iter()
                .all(|date| dates::parse_date(date).is_some());
        if !week_fits || !dates_fit {
            return Err(fail::invalid(
                "Keep at least one working day a week, and at most 200 single days off.",
                "Bitte mindestens einen Arbeitstag in der Woche und höchstens 200 einzelne freie Tage.",
            ));
        }
        for date in &mut self.dates {
            *date = dates::date_text(dates::parse_date(date).unwrap_or_default());
        }
        Ok(Json(self))
    }

    pub fn has(&self, at: i64) -> bool {
        let day = at.div_euclid(DAY);
        self.weekdays.contains(&(day + 3).rem_euclid(7))
            || self.dates.contains(&dates::date_text(day * DAY))
    }

    pub fn worked(&self, after: i64, until: i64) -> i64 {
        let days = after.div_euclid(DAY) + 1..=until.div_euclid(DAY);
        days.filter(|day| !self.has(day * DAY)).count() as i64
    }
}
