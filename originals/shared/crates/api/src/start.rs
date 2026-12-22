use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

use crate::files::FileEntry;
use crate::wiki::WikiRecent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum HomeDay {
    Today,
    Tomorrow,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeEvent {
    pub id: String,
    pub title: String,
    #[ts(type = "number")]
    pub start_ms: i64,
    #[ts(type = "number")]
    pub end_ms: i64,
    pub all_day: bool,
    pub location: String,
    pub join_url: Option<String>,
    pub color: String,
    pub finished: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeEvents {
    pub day: HomeDay,
    pub items: Vec<HomeEvent>,
    pub tomorrow: Option<HomeEvent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WaitingItem {
    #[serde(rename_all = "camelCase")]
    Invitation {
        id: String,
        event_id: String,
        calendar_id: String,
        uid: String,
        title: String,
        #[ts(type = "number")]
        start_ms: i64,
        organizer: String,
    },
    #[serde(rename_all = "camelCase")]
    Shared {
        id: String,
        #[ts(type = "number")]
        file_id: i64,
        name: String,
        by: String,
        #[ts(type = "number")]
        at: i64,
        is_dir: bool,
    },
    #[serde(rename_all = "camelCase")]
    Notice {
        id: String,
        notice_kind: String,
        details: BTreeMap<String, String>,
        #[ts(type = "number")]
        at: i64,
    },
    #[serde(rename_all = "camelCase")]
    Storage {
        id: String,
        #[ts(type = "number")]
        used_bytes: i64,
        #[ts(type = "number")]
        quota_bytes: i64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct AdminNote {
    pub kind: String,
    pub details: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeIssue {
    pub key: String,
    pub project_key: String,
    pub summary: String,
    pub priority: i32,
    pub due_date: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeView {
    pub events: Option<HomeEvents>,
    pub waiting: Option<Vec<WaitingItem>>,
    pub recent: Option<Vec<FileEntry>>,
    pub wiki: Option<Vec<WikiRecent>>,
    pub notes: Option<Vec<AdminNote>>,
    pub issues: Vec<HomeIssue>,
    pub start_page: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CompanionView {
    pub events: Option<HomeEvents>,
    pub issues: Vec<HomeIssue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct StartPageRequest {
    pub page: String,
}

pub fn export_start_types(config: &Config) -> Result<(), ExportError> {
    HomeDay::export_all(config)?;
    HomeEvent::export_all(config)?;
    HomeEvents::export_all(config)?;
    WaitingItem::export_all(config)?;
    AdminNote::export_all(config)?;
    HomeIssue::export_all(config)?;
    HomeView::export_all(config)?;
    CompanionView::export_all(config)?;
    StartPageRequest::export_all(config)?;
    crate::files::SelectedIds::export_all(config)?;
    crate::files::PlaceKind::export_all(config)?;
    crate::files::FilePlace::export_all(config)?;

    Ok(())
}
