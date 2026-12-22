use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::office::DocNode;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    #[ts(type = "number")]
    pub id: i64,
    pub key: String,
    pub name: String,
    pub description: String,
    #[ts(type = "number | null")]
    pub lead_id: Option<i64>,
    pub lead_name: Option<String>,
    pub color: String,
    pub kind: String,
    #[ts(type = "number")]
    pub created_at: i64,
    pub archived: bool,
    pub starred: bool,
    pub role: i32,
    #[ts(type = "number")]
    pub open_issues: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProjectMemberView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    #[ts(type = "number | null")]
    pub group_id: Option<i64>,
    pub name: String,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueTypeView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub level: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStatusView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub category: String,
    pub position: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct TransitionView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    #[ts(type = "number | null")]
    pub from_status_id: Option<i64>,
    #[ts(type = "number")]
    pub to_status_id: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BoardColumnView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub position: i32,
    pub wip_limit: Option<i32>,
    #[ts(type = "number[]")]
    pub status_ids: Vec<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ComponentView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct VersionView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub start_date: Option<String>,
    pub release_date: Option<String>,
    pub description: String,
    pub released: bool,
    pub archived: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CustomFieldView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub options: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SprintView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub project_id: i64,
    pub name: String,
    pub goal: String,
    pub state: String,
    #[ts(type = "number | null")]
    pub starts_at: Option<i64>,
    #[ts(type = "number | null")]
    pub ends_at: Option<i64>,
    #[ts(type = "number | null")]
    pub completed_at: Option<i64>,
    pub committed_points: Option<f64>,
    pub completed_points: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProjectConfigView {
    pub types: Vec<IssueTypeView>,
    pub statuses: Vec<WorkflowStatusView>,
    pub transitions: Vec<TransitionView>,
    pub columns: Vec<BoardColumnView>,
    pub components: Vec<ComponentView>,
    pub versions: Vec<VersionView>,
    pub fields: Vec<CustomFieldView>,
    pub members: Vec<ProjectMemberView>,
    pub sprints: Vec<SprintView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueRowView {
    #[ts(type = "number")]
    pub id: i64,
    pub key: String,
    #[ts(type = "number")]
    pub project_id: i64,
    pub project_key: String,
    #[ts(type = "number")]
    pub number: i64,
    pub summary: String,
    #[ts(type = "number")]
    pub type_id: i64,
    #[ts(type = "number")]
    pub status_id: i64,
    pub priority: i32,
    #[ts(type = "number | null")]
    pub assignee_id: Option<i64>,
    pub assignee_name: Option<String>,
    #[ts(type = "number | null")]
    pub reporter_id: Option<i64>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub points: Option<f64>,
    #[ts(type = "number | null")]
    pub parent_id: Option<i64>,
    pub parent_key: Option<String>,
    pub parent_summary: Option<String>,
    #[ts(type = "number | null")]
    pub sprint_id: Option<i64>,
    pub rank: String,
    pub labels: Vec<String>,
    pub resolved: bool,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number")]
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssuePerson {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueLinkView {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: String,
    pub outward: bool,
    pub other: String,
    pub other_summary: String,
    pub other_resolved: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueAttachmentView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub node_id: i64,
    pub name: Option<String>,
    #[ts(type = "number | null")]
    pub size: Option<i64>,
    pub accessible: bool,
    pub added_by: Option<String>,
    #[ts(type = "number")]
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueCommentView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub author_id: Option<i64>,
    pub author_name: Option<String>,
    pub body: DocNode,
    pub body_text: String,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number | null")]
    pub edited_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueActivityView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub actor_id: Option<i64>,
    pub actor_name: Option<String>,
    #[ts(type = "number")]
    pub at: i64,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueDetailView {
    pub issue: IssueRowView,
    pub description: Option<DocNode>,
    pub resolution: Option<String>,
    pub original_estimate: Option<i32>,
    pub remaining_estimate: Option<i32>,
    #[ts(type = "number")]
    pub time_spent: i64,
    pub worklogs: Vec<WorklogView>,
    #[ts(type = "number[]")]
    pub component_ids: Vec<i64>,
    #[ts(type = "number[]")]
    pub version_ids: Vec<i64>,
    #[ts(type = "Record<string, JsonValue>")]
    pub values: BTreeMap<String, Value>,
    pub links: Vec<IssueLinkView>,
    pub watchers: Vec<IssuePerson>,
    pub watching: bool,
    pub attachments: Vec<IssueAttachmentView>,
    pub subtasks: Vec<IssueRowView>,
    pub comments: Vec<IssueCommentView>,
    pub activity: Vec<IssueActivityView>,
    pub transitions: Vec<TransitionView>,
    pub may_edit: bool,
    pub reporter_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WorklogView {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub minutes: i32,
    pub worked_on: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BoardView {
    pub columns: Vec<BoardColumnView>,
    pub issues: Vec<IssueRowView>,
    pub sprint: Option<SprintView>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BacklogView {
    pub issues: Vec<IssueRowView>,
    pub epics: Vec<IssueRowView>,
    pub sprints: Vec<SprintView>,
}
