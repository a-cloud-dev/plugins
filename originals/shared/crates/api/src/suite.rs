use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeMailRow {
    #[ts(type = "number")]
    pub thread_id: i64,
    #[ts(type = "number")]
    pub mailbox_id: i64,
    pub subject: String,
    pub from: String,
    #[ts(type = "number")]
    pub sent_at: i64,
    #[ts(type = "number")]
    pub unseen: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeMail {
    #[ts(type = "number")]
    pub unseen: i64,
    pub latest: Vec<HomeMailRow>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeChatRoom {
    pub id: String,
    pub name: String,
    #[ts(type = "number")]
    pub unread: i64,
    pub preview: String,
    #[ts(type = "number")]
    pub latest_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct HomeChat {
    #[ts(type = "number")]
    pub unread: i64,
    pub rooms: Vec<HomeChatRoom>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SuiteBadges {
    #[ts(type = "number")]
    pub mail: i64,
    #[ts(type = "number")]
    pub chat: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub theme: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ThemeRequest {
    pub theme: String,
}

pub fn export_suite_types(config: &Config) -> Result<(), ExportError> {
    HomeMailRow::export_all(config)?;
    HomeMail::export_all(config)?;
    HomeChatRoom::export_all(config)?;
    HomeChat::export_all(config)?;
    SuiteBadges::export_all(config)?;
    Preferences::export_all(config)?;
    ThemeRequest::export_all(config)?;
    Ok(())
}
