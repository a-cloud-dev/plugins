use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::{Config, ExportError, TS};

use crate::wiki::WikiRole;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub enum WikiStarter {
    Blank,
    Team,
    Knowledge,
    Project,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiSpaceRequest {
    pub key: String,
    pub name: String,
    pub description: String,
    pub emoji: String,
    pub color: String,
    pub default_role: Option<WikiRole>,
    pub starter: Option<WikiStarter>,
    pub locale: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiGrantRequest {
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    #[ts(type = "number | null")]
    pub group_id: Option<i64>,
    pub role: Option<WikiRole>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiNewPageRequest {
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    pub title: String,
    pub template: Option<String>,
    pub locale: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiDraftRequest {
    pub title: String,
    #[ts(type = "JsonValue")]
    pub model: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiPublishRequest {
    pub title: String,
    #[ts(type = "JsonValue")]
    pub model: Value,
    pub expected_version: Option<i32>,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiSaved {
    #[ts(type = "number")]
    pub saved_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiLocaleRequest {
    pub locale: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiPublished {
    pub version: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiLookRequest {
    pub emoji: String,
    pub cover: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiMoveRequest {
    #[ts(type = "number")]
    pub space_id: i64,
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    #[ts(type = "number | null")]
    pub before_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiCopyRequest {
    #[ts(type = "number")]
    pub space_id: i64,
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    pub with_children: bool,
    pub locale: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiStateRequest {
    pub state: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiLabelsRequest {
    pub labels: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiToggleRequest {
    pub on: bool,
    pub emoji: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiGranteeRef {
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    #[ts(type = "number | null")]
    pub group_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiRestrictionsRequest {
    pub view: Vec<WikiGranteeRef>,
    pub edit: Vec<WikiGranteeRef>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiCommentRequest {
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    pub body: String,
    #[ts(type = "JsonValue | null")]
    pub anchor: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiCommentUpdate {
    pub body: Option<String>,
    pub resolved: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiTemplateRequest {
    pub title: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiHomeRequest {
    #[ts(type = "number")]
    pub page_id: i64,
}

pub fn export_wiki_request_types(config: &Config) -> Result<(), ExportError> {
    WikiStarter::export_all(config)?;
    WikiSpaceRequest::export_all(config)?;
    WikiGrantRequest::export_all(config)?;
    WikiNewPageRequest::export_all(config)?;
    WikiDraftRequest::export_all(config)?;
    WikiPublishRequest::export_all(config)?;
    WikiSaved::export_all(config)?;
    WikiPublished::export_all(config)?;
    WikiLocaleRequest::export_all(config)?;
    WikiLookRequest::export_all(config)?;
    WikiMoveRequest::export_all(config)?;
    WikiCopyRequest::export_all(config)?;
    WikiStateRequest::export_all(config)?;
    WikiLabelsRequest::export_all(config)?;
    WikiToggleRequest::export_all(config)?;
    WikiGranteeRef::export_all(config)?;
    WikiRestrictionsRequest::export_all(config)?;
    WikiCommentRequest::export_all(config)?;
    WikiCommentUpdate::export_all(config)?;
    WikiTemplateRequest::export_all(config)?;
    WikiHomeRequest::export_all(config)?;
    Ok(())
}
