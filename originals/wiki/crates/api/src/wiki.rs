use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::{Config, ExportError, TS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub enum WikiRole {
    View,
    Comment,
    Edit,
    Admin,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiPerson {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiSpaceView {
    #[ts(type = "number")]
    pub id: i64,
    pub key: String,
    pub name: String,
    pub description: String,
    pub emoji: String,
    pub color: String,
    pub personal: bool,
    pub archived: bool,
    pub default_role: Option<WikiRole>,
    #[ts(type = "number | null")]
    pub home_page_id: Option<i64>,
    pub role: WikiRole,
    pub starred: bool,
    pub watching: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiNode {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub space_id: i64,
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    pub title: String,
    pub emoji: String,
    pub has_children: bool,
    pub published: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiReaction {
    pub emoji: String,
    #[ts(type = "number")]
    pub count: i64,
    pub mine: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiPageView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub space_id: i64,
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    pub title: String,
    pub emoji: String,
    pub cover: String,
    pub owner: WikiPerson,
    pub state: String,
    pub role: WikiRole,
    pub published: bool,
    pub version: i32,
    #[ts(type = "JsonValue")]
    pub model: Value,
    #[ts(type = "number")]
    pub created_at: i64,
    pub last_editor: Option<WikiPerson>,
    #[ts(type = "number | null")]
    pub last_edited_at: Option<i64>,
    pub has_draft: bool,
    pub starred: bool,
    pub watching: bool,
    pub labels: Vec<String>,
    pub reactions: Vec<WikiReaction>,
    #[ts(type = "number")]
    pub viewers: i64,
    pub restricted: bool,
    pub backlinks: Vec<WikiNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiDraftView {
    pub title: String,
    #[ts(type = "JsonValue")]
    pub model: Value,
    pub base_version: i32,
    pub version: i32,
    pub from_draft: bool,
    #[ts(type = "number")]
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiVersionView {
    pub number: i32,
    pub title: String,
    pub author: Option<WikiPerson>,
    #[ts(type = "number")]
    pub created_at: i64,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiVersionContent {
    pub version: WikiVersionView,
    #[ts(type = "JsonValue")]
    pub model: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiComment {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    pub author: Option<WikiPerson>,
    pub body: String,
    #[ts(type = "JsonValue | null")]
    pub anchor: Option<Value>,
    #[ts(type = "number | null")]
    pub resolved_at: Option<i64>,
    pub resolved_by: Option<String>,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number | null")]
    pub edited_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiGrant {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    #[ts(type = "number | null")]
    pub group_id: Option<i64>,
    pub name: String,
    pub role: WikiRole,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiRestriction {
    pub kind: String,
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    #[ts(type = "number | null")]
    pub group_id: Option<i64>,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiPageHit {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub space_id: i64,
    pub space_key: String,
    pub space_name: String,
    pub title: String,
    pub emoji: String,
    pub excerpt: String,
    pub last_editor: Option<String>,
    #[ts(type = "number | null")]
    pub last_edited_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiRecent {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub space_id: i64,
    pub space_key: String,
    pub space_name: String,
    pub title: String,
    pub emoji: String,
    #[ts(type = "number")]
    pub at: i64,
    pub editor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiTemplate {
    pub id: String,
    pub title: String,
    pub emoji: String,
    pub description: String,
    pub custom: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiTrashEntry {
    #[ts(type = "number")]
    pub id: i64,
    pub title: String,
    pub emoji: String,
    #[ts(type = "number")]
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiHome {
    pub spaces: Vec<WikiSpaceView>,
    pub visited: Vec<WikiRecent>,
    pub updated: Vec<WikiRecent>,
    pub starred: Vec<WikiRecent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiLabelCount {
    pub label: String,
    #[ts(type = "number")]
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WikiAttachment {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub page_id: i64,
    pub name: String,
    pub mime: String,
    #[ts(type = "number")]
    pub size: i64,
    pub url: String,
}

pub fn export_wiki_types(config: &Config) -> Result<(), ExportError> {
    WikiRole::export_all(config)?;
    WikiSpaceView::export_all(config)?;
    WikiNode::export_all(config)?;
    WikiPageView::export_all(config)?;
    WikiDraftView::export_all(config)?;
    WikiVersionView::export_all(config)?;
    WikiVersionContent::export_all(config)?;
    WikiComment::export_all(config)?;
    WikiGrant::export_all(config)?;
    WikiRestriction::export_all(config)?;
    WikiPageHit::export_all(config)?;
    WikiRecent::export_all(config)?;
    WikiTemplate::export_all(config)?;
    WikiTrashEntry::export_all(config)?;
    WikiHome::export_all(config)?;
    WikiLabelCount::export_all(config)?;
    WikiAttachment::export_all(config)?;
    crate::wiki_requests::export_wiki_request_types(config)
}
