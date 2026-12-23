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

    pub fn worked_seconds(&self, from: i64, until: i64) -> i64 {
        let free = (from.div_euclid(DAY)..=until.div_euclid(DAY))
            .map(|day| day * DAY)
            .filter(|day| self.has(*day))
            .map(|day| (until.min(day + DAY) - from.max(day)).max(0));
        (until - from - free.sum::<i64>()).max(0)
    }

    pub fn worked(&self, after: i64, until: i64) -> i64 {
        let days = after.div_euclid(DAY) + 1..=until.div_euclid(DAY);
        days.filter(|day| !self.has(day * DAY)).count() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_days_do_not_count_into_the_time_worked() {
        let off = DaysOff {
            weekdays: vec![5, 6],
            dates: Vec::new(),
        };
        let friday_noon = 1_798_200_000 / DAY * DAY;
        let friday = (0..7)
            .map(|n| friday_noon + n * DAY)
            .find(|day| (day.div_euclid(DAY) + 3).rem_euclid(7) == 4)
            .unwrap_or_default()
            + DAY / 2;
        assert_eq!(off.worked_seconds(friday, friday + 3 * DAY), DAY);
        assert_eq!(off.worked_seconds(friday, friday + DAY), DAY / 2);
        assert_eq!(DaysOff::default().worked_seconds(friday, friday + DAY), DAY);
    }
}
