use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::projects::{IssueRowView, SprintView};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssuePage {
    pub issues: Vec<IssueRowView>,
    #[ts(type = "number")]
    pub total: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueHitView {
    #[ts(type = "number")]
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub project_name: String,
    pub resolved: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueFilterView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub query: String,
    #[ts(type = "number")]
    pub owner_id: i64,
    pub owner_name: String,
    pub mine: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueFilterShareView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    #[ts(type = "number | null")]
    pub group_id: Option<i64>,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueNoticeView {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: String,
    pub issue_key: String,
    pub issue_summary: String,
    pub actor_name: Option<String>,
    #[ts(type = "number")]
    pub created_at: i64,
    pub read: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProjectWorkView {
    pub assigned: Vec<IssueRowView>,
    pub recent: Vec<IssueRowView>,
    #[ts(type = "number")]
    pub unread: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BurndownPoint {
    #[ts(type = "number")]
    pub at: i64,
    pub remaining: f64,
    pub ideal: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct FlowPoint {
    #[ts(type = "number")]
    pub at: i64,
    #[ts(type = "number")]
    pub todo: i64,
    #[ts(type = "number")]
    pub progress: i64,
    #[ts(type = "number")]
    pub done: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct VelocityBar {
    pub sprint: String,
    pub committed: f64,
    pub completed: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CreatedResolvedPoint {
    #[ts(type = "number")]
    pub at: i64,
    #[ts(type = "number")]
    pub created: i64,
    #[ts(type = "number")]
    pub resolved: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProjectReportView {
    pub sprint: Option<SprintView>,
    #[ts(type = "number")]
    pub sprint_done: i64,
    #[ts(type = "number")]
    pub sprint_open: i64,
    pub burndown: Vec<BurndownPoint>,
    pub flow: Vec<FlowPoint>,
    pub velocity: Vec<VelocityBar>,
    pub throughput: Vec<CreatedResolvedPoint>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueSearchHits {
    pub issues: Vec<IssueHitView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MentionPerson {
    #[ts(type = "number")]
    pub id: i64,
    pub username: String,
    pub display_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MemberGroup {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MemberCandidates {
    pub people: Vec<MentionPerson>,
    pub groups: Vec<MemberGroup>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueImportFailure {
    #[ts(type = "number")]
    pub row: usize,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueImportResult {
    #[ts(type = "number")]
    pub created: usize,
    pub failed: Vec<IssueImportFailure>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProjectRuleView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub event: String,
    #[ts(type = "number | null")]
    pub to_status_id: Option<i64>,
    pub action: String,
    pub argument: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct NewProjectRuleRequest {
    pub name: String,
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub to_status_id: Option<i64>,
    pub action: String,
    pub argument: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct GadgetView {
    #[ts(type = "number")]
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub query: String,
    pub group_by: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct GadgetBucket {
    pub label: String,
    #[ts(type = "number")]
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct GadgetDataView {
    pub gadget: GadgetView,
    #[ts(type = "number")]
    pub total: i64,
    pub issues: Vec<IssueRowView>,
    pub buckets: Vec<GadgetBucket>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct NewGadgetRequest {
    pub title: String,
    pub kind: String,
    pub query: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct EpicProgress {
    #[ts(type = "number")]
    pub epic_id: i64,
    #[ts(type = "number")]
    pub total: i64,
    #[ts(type = "number")]
    pub done: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ReleaseView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub start_date: Option<String>,
    pub release_date: Option<String>,
    pub description: String,
    pub released: bool,
    pub archived: bool,
    #[ts(type = "number")]
    pub total: i64,
    #[ts(type = "number")]
    pub done: i64,
}
