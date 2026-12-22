use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct RoomView {
    pub code: String,
    pub title: String,
    pub lobby: bool,
    pub chat: bool,
    pub link: String,
    pub host: bool,
    pub event_uid: Option<String>,
    #[ts(type = "number")]
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MeetHome {
    pub rooms: Vec<RoomView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CreateMeetingRequest {
    #[serde(default)]
    pub title: String,
    #[serde(default = "lobby_by_default")]
    pub lobby: bool,
    #[serde(default)]
    pub event_uid: Option<String>,
}

const fn lobby_by_default() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct JoinMeetingRequest {
    pub code: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct GuestNameRequest {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct AdmissionDecision {
    pub admit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatSetting {
    pub chat: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub enum JoinState {
    NeedsName,
    Waiting,
    Ready,
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct GuestRequestView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    #[ts(type = "number")]
    pub requested_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MeetAccess {
    pub state: JoinState,
    pub name: String,
    pub signed_in: bool,
    pub requests: Vec<GuestRequestView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CallToken {
    pub token: String,
    pub url: String,
    pub identity: String,
    pub name: String,
    #[ts(type = "number")]
    pub expires_at: i64,
}

pub fn export_calls_types(config: &Config) -> Result<(), ExportError> {
    RoomView::export_all(config)?;
    MeetHome::export_all(config)?;
    CreateMeetingRequest::export_all(config)?;
    JoinMeetingRequest::export_all(config)?;
    GuestNameRequest::export_all(config)?;
    AdmissionDecision::export_all(config)?;
    ChatSetting::export_all(config)?;
    JoinState::export_all(config)?;
    GuestRequestView::export_all(config)?;
    MeetAccess::export_all(config)?;
    CallToken::export_all(config)?;
    Ok(())
}
