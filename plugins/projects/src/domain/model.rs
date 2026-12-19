use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Error, Result};

fn nullable<'de, D, T>(deserializer: D) -> std::result::Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Viewer,
    Member,
    Admin,
}

impl Role {
    pub const fn action(self) -> &'static str {
        match self {
            Self::Viewer => crate::iam::catalogue::PROJECT_VIEW,
            Self::Member => crate::iam::catalogue::PROJECT_EDIT,
            Self::Admin => crate::iam::catalogue::PROJECT_ADMIN,
        }
    }

    pub const fn level(self) -> i32 {
        match self {
            Self::Viewer => 1,
            Self::Member => 2,
            Self::Admin => 3,
        }
    }

    pub const fn from_level(level: i32) -> Option<Self> {
        match level {
            1 => Some(Self::Viewer),
            2 => Some(Self::Member),
            3 => Some(Self::Admin),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Viewer => "viewer",
            Self::Member => "member",
            Self::Admin => "admin",
        }
    }

    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "viewer" => Ok(Self::Viewer),
            "member" => Ok(Self::Member),
            "admin" => Ok(Self::Admin),
            _ => Err(Error::invalid("role", "use admin, member or viewer")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub description: String,
    pub lead_id: Option<i64>,
    pub lead_name: Option<String>,
    pub color: String,
    pub kind: String,
    pub created_at: i64,
    pub archived: bool,
    pub starred: bool,
    pub role: i32,
    pub open_issues: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub id: i64,
    pub user_id: Option<i64>,
    pub group_id: Option<i64>,
    pub name: String,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct IssueType {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub level: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub id: i64,
    pub name: String,
    pub category: String,
    pub position: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Transition {
    pub id: i64,
    pub name: String,
    pub from_status_id: Option<i64>,
    pub to_status_id: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Column {
    pub id: i64,
    pub name: String,
    pub position: i32,
    pub wip_limit: Option<i32>,
    pub status_ids: Vec<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FixVersion {
    pub id: i64,
    pub name: String,
    pub start_date: Option<String>,
    pub release_date: Option<String>,
    pub description: String,
    pub released: bool,
    pub archived: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomField {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub options: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub types: Vec<IssueType>,
    pub statuses: Vec<Status>,
    pub transitions: Vec<Transition>,
    pub columns: Vec<Column>,
    pub components: Vec<Component>,
    pub versions: Vec<FixVersion>,
    pub fields: Vec<CustomField>,
    pub members: Vec<Member>,
    pub sprints: Vec<Sprint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Sprint {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub goal: String,
    pub state: String,
    pub starts_at: Option<i64>,
    pub ends_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub committed_points: Option<f64>,
    pub completed_points: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct IssueRow {
    pub id: i64,
    pub key: String,
    pub project_id: i64,
    pub project_key: String,
    pub number: i64,
    pub summary: String,
    pub type_id: i64,
    pub status_id: i64,
    pub priority: i32,
    pub assignee_id: Option<i64>,
    pub assignee_name: Option<String>,
    pub reporter_id: Option<i64>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub points: Option<f64>,
    pub parent_id: Option<i64>,
    pub parent_key: Option<String>,
    pub parent_summary: Option<String>,
    pub sprint_id: Option<i64>,
    pub rank: String,
    pub labels: Vec<String>,
    pub resolved: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PersonRef {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LinkView {
    pub id: i64,
    pub kind: String,
    pub outward: bool,
    pub other: String,
    pub other_summary: String,
    pub other_resolved: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentView {
    pub id: i64,
    pub node_id: i64,
    pub name: Option<String>,
    pub size: Option<i64>,
    pub accessible: bool,
    pub added_by: Option<String>,
    pub created_at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct CommentView {
    pub id: i64,
    pub author_id: Option<i64>,
    pub author_name: Option<String>,
    #[serde(skip)]
    pub body_json: sqlx::types::Json<Value>,
    pub body_text: String,
    pub created_at: i64,
    pub edited_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ActivityView {
    pub id: i64,
    pub actor_id: Option<i64>,
    pub actor_name: Option<String>,
    pub at: i64,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueDetail {
    pub issue: IssueRow,
    pub description: Option<Value>,
    pub resolution: Option<String>,
    pub original_estimate: Option<i32>,
    pub remaining_estimate: Option<i32>,
    pub time_spent: i64,
    pub worklogs: Vec<super::Worklog>,
    pub component_ids: Vec<i64>,
    pub version_ids: Vec<i64>,
    pub values: BTreeMap<String, Value>,
    pub links: Vec<LinkView>,
    pub watchers: Vec<PersonRef>,
    pub watching: bool,
    pub attachments: Vec<AttachmentView>,
    pub subtasks: Vec<IssueRow>,
    pub comments: Vec<Comment>,
    pub activity: Vec<ActivityView>,
    pub transitions: Vec<Transition>,
    pub may_edit: bool,
    pub reporter_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: i64,
    pub author_id: Option<i64>,
    pub author_name: Option<String>,
    pub body: Value,
    pub body_text: String,
    pub created_at: i64,
    pub edited_at: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewIssue {
    pub type_id: i64,
    pub summary: String,
    pub description: Option<Value>,
    pub priority: Option<i32>,
    pub assignee_id: Option<i64>,
    pub parent_id: Option<i64>,
    pub sprint_id: Option<i64>,
    pub status_id: Option<i64>,
    pub labels: Vec<String>,
    pub due_date: Option<String>,
    pub points: Option<f64>,
    pub component_ids: Vec<i64>,
    pub version_ids: Vec<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssuePatch {
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default, deserialize_with = "nullable")]
    pub description: Option<Option<Value>>,
    #[serde(default)]
    pub type_id: Option<i64>,
    #[serde(default)]
    pub priority: Option<i32>,
    #[serde(default, deserialize_with = "nullable")]
    pub assignee_id: Option<Option<i64>>,
    #[serde(default, deserialize_with = "nullable")]
    pub parent_id: Option<Option<i64>>,
    #[serde(default)]
    pub labels: Option<Vec<String>>,
    #[serde(default, deserialize_with = "nullable")]
    pub start_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    pub due_date: Option<Option<String>>,
    #[serde(default, deserialize_with = "nullable")]
    pub points: Option<Option<f64>>,
    #[serde(default, deserialize_with = "nullable")]
    pub original_estimate: Option<Option<i32>>,
    #[serde(default, deserialize_with = "nullable")]
    pub remaining_estimate: Option<Option<i32>>,
    #[serde(default)]
    pub component_ids: Option<Vec<i64>>,
    #[serde(default)]
    pub version_ids: Option<Vec<i64>>,
    #[serde(default)]
    pub values: Option<BTreeMap<String, Option<Value>>>,
}
