use serde::{Deserialize, Serialize};

use super::service::Calendars;
use crate::{Error, Result};

const VIEWS: [&str; 7] = [
    "day", "4days", "week", "workweek", "month", "year", "agenda",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(sqlx::FromRow)]
struct Row {
    week_start: i16,
    show_weekends: bool,
    show_week_numbers: bool,
    work_start: i16,
    work_end: i16,
    work_days: i16,
    second_zone: String,
    default_reminder: Option<i32>,
    default_view: String,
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
            default_reminder: None,
            default_view: "week".to_owned(),
        }
    }
}

fn mask_of(days: &[u8]) -> i16 {
    days.iter().fold(0, |mask, day| mask | (1 << (day - 1)))
}

fn days_of(mask: i16) -> Vec<u8> {
    (1..=7u8)
        .filter(|day| mask & (1 << (day - 1)) != 0)
        .collect()
}

impl From<Row> for Settings {
    fn from(row: Row) -> Self {
        Self {
            week_start: u8::try_from(row.week_start).unwrap_or(1),
            show_weekends: row.show_weekends,
            show_week_numbers: row.show_week_numbers,
            work_start: u16::try_from(row.work_start).unwrap_or(540),
            work_end: u16::try_from(row.work_end).unwrap_or(1020),
            work_days: days_of(row.work_days),
            second_zone: Some(row.second_zone).filter(|zone| !zone.is_empty()),
            default_reminder: row
                .default_reminder
                .and_then(|minutes| u32::try_from(minutes).ok()),
            default_view: row.default_view,
        }
    }
}

fn check(settings: &Settings) -> Result<()> {
    let invalid = |field, reason: &str| Err(Error::invalid(field, reason));
    if !(1..=7).contains(&settings.week_start) {
        return invalid("weekStart", "use 1 for Monday to 7 for Sunday");
    }
    if settings.work_start >= settings.work_end || settings.work_end > 1440 {
        return invalid("workEnd", "the working day must end after it starts");
    }
    if settings.work_days.iter().any(|day| !(1..=7).contains(day)) {
        return invalid("workDays", "use 1 for Monday to 7 for Sunday");
    }
    if settings
        .default_reminder
        .is_some_and(|minutes| minutes > 40_320)
    {
        return invalid("defaultReminder", "at most four weeks");
    }
    if !VIEWS.contains(&settings.default_view.as_str()) {
        return invalid("defaultView", "unknown view");
    }
    super::checks::check_zone(settings.second_zone.as_deref())
}

impl Calendars {
    pub async fn settings(&self, user: i64) -> Result<Settings> {
        let row: Option<Row> = sqlx::query_as(
            "SELECT week_start, show_weekends, show_week_numbers, work_start, work_end, work_days, \
             second_zone, default_reminder, default_view FROM calendar_settings WHERE user_id = $1",
        )
        .bind(user)
        .fetch_optional(self.collections.pool())
        .await?;
        Ok(row.map_or_else(Settings::default, Settings::from))
    }

    pub async fn save_settings(&self, user: i64, settings: &Settings) -> Result<Settings> {
        check(settings)?;
        sqlx::query(
            "INSERT INTO calendar_settings (user_id, week_start, show_weekends, show_week_numbers, \
             work_start, work_end, work_days, second_zone, default_reminder, default_view) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
             ON CONFLICT (user_id) DO UPDATE SET week_start = $2, show_weekends = $3, \
             show_week_numbers = $4, work_start = $5, work_end = $6, work_days = $7, \
             second_zone = $8, default_reminder = $9, default_view = $10",
        )
        .bind(user)
        .bind(i16::from(settings.week_start))
        .bind(settings.show_weekends)
        .bind(settings.show_week_numbers)
        .bind(i16::try_from(settings.work_start).unwrap_or(540))
        .bind(i16::try_from(settings.work_end).unwrap_or(1020))
        .bind(mask_of(&settings.work_days))
        .bind(settings.second_zone.clone().unwrap_or_default())
        .bind(
            settings
                .default_reminder
                .and_then(|minutes| i32::try_from(minutes).ok()),
        )
        .bind(&settings.default_view)
        .execute(self.collections.pool())
        .await?;
        self.settings(user).await
    }
}
