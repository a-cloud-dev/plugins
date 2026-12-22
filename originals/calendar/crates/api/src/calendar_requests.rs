use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

use crate::calendar::{
    AlertOffset, CalendarEventView, EventFields, EventKind, EventPatch, EventStatus,
    FreeBusyStatus, Frequency, Link, LinkKind, NDay, Participant, ParticipantKind, ParticipantRole,
    ParticipationStatus, Privacy, RecurrenceOverride, RecurrenceRule, Weekday,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    This,
    Following,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum CalendarKind {
    Personal,
    Team,
    Resource,
    Holidays,
    Person,
    External,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CalendarRights {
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CalendarView {
    pub id: String,
    pub name: String,
    pub color: String,
    pub kind: CalendarKind,
    pub rights: CalendarRights,
    pub is_default: bool,
    pub owner: Option<String>,
    pub time_zone: Option<String>,
    pub subscription: Option<CalendarFeed>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CalendarFeed {
    pub url: String,
    pub refresh_seconds: u32,
    #[ts(type = "number | null")]
    pub last_fetched_ms: Option<i64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SubscribeCalendarRequest {
    pub name: String,
    pub color: String,
    pub url: String,
    pub refresh_seconds: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CalendarImportResult {
    pub added: u32,
    pub updated: u32,
    pub removed: u32,
    pub skipped: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CalendarSettings {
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CreateCalendarRequest {
    pub name: String,
    pub color: String,
    pub time_zone: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCalendarRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_seconds: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct Occurrence {
    pub event_id: String,
    pub recurrence_id: Option<String>,
    #[ts(type = "number")]
    pub start_ms: i64,
    #[ts(type = "number")]
    pub end_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct EventRange {
    #[ts(type = "number")]
    pub from_ms: i64,
    #[ts(type = "number")]
    pub to_ms: i64,
    pub events: Vec<CalendarEventView>,
    pub occurrences: Vec<Occurrence>,
    pub is_truncated: bool,
    pub truncated_events: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CreateEventRequest {
    pub calendar_id: String,
    pub fields: EventFields,
    pub recurrence_rules: Vec<RecurrenceRule>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEventRequest {
    pub scope: Scope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recurrence_id: Option<String>,
    pub patch: EventPatch,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recurrence_rules: Option<Vec<RecurrenceRule>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_to_calendar: Option<String>,
    #[ts(type = "number")]
    pub expected_sequence: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct EventChange {
    pub id: String,
    pub after: Option<CalendarEventView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct EventChanges {
    pub change_id: String,
    pub changes: Vec<EventChange>,
    pub not_notified: Vec<String>,
}

pub fn export_calendar_types(config: &Config) -> Result<(), ExportError> {
    AlertOffset::export_all(config)?;
    CalendarEventView::export_all(config)?;
    CalendarFeed::export_all(config)?;
    CalendarKind::export_all(config)?;
    CalendarSettings::export_all(config)?;
    CalendarImportResult::export_all(config)?;
    SubscribeCalendarRequest::export_all(config)?;
    CalendarRights::export_all(config)?;
    CalendarView::export_all(config)?;
    CreateCalendarRequest::export_all(config)?;
    CreateEventRequest::export_all(config)?;
    EventChange::export_all(config)?;
    EventChanges::export_all(config)?;
    EventFields::export_all(config)?;
    EventKind::export_all(config)?;
    EventPatch::export_all(config)?;
    EventRange::export_all(config)?;
    EventStatus::export_all(config)?;
    Frequency::export_all(config)?;
    FreeBusyStatus::export_all(config)?;
    Link::export_all(config)?;
    LinkKind::export_all(config)?;
    NDay::export_all(config)?;
    Occurrence::export_all(config)?;
    Participant::export_all(config)?;
    ParticipantKind::export_all(config)?;
    ParticipantRole::export_all(config)?;
    ParticipationStatus::export_all(config)?;
    Privacy::export_all(config)?;
    RecurrenceOverride::export_all(config)?;
    RecurrenceRule::export_all(config)?;
    Scope::export_all(config)?;
    UpdateCalendarRequest::export_all(config)?;
    UpdateEventRequest::export_all(config)?;
    Weekday::export_all(config)?;
    Ok(())
}
