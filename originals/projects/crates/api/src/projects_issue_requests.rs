use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::office::DocNode;

mod nullable {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S, T>(value: &Option<Option<T>>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        T: Serialize,
    {
        match value {
            Some(inner) => inner.serialize(serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
    where
        D: Deserializer<'de>,
        T: Deserialize<'de>,
    {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct CreateIssueRequest {
    #[ts(type = "number")]
    pub type_id: i64,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<DocNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub assignee_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub parent_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub sprint_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub status_id: Option<i64>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<f64>,
    #[serde(default)]
    #[ts(type = "number[]")]
    pub component_ids: Vec<i64>,
    #[serde(default)]
    #[ts(type = "number[]")]
    pub version_ids: Vec<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct IssuePatchRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "DocNode | null")]
    pub description: Option<Option<DocNode>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub type_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i32>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub assignee_id: Option<Option<i64>>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub parent_id: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "string | null")]
    pub start_date: Option<Option<String>>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "string | null")]
    pub due_date: Option<Option<String>>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub points: Option<Option<f64>>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub original_estimate: Option<Option<i32>>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub remaining_estimate: Option<Option<i32>>,
    #[ts(type = "number[]")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component_ids: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number[]")]
    pub version_ids: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "Record<string, JsonValue | null>")]
    pub values: Option<BTreeMap<String, Option<Value>>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct MoveIssueRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub status_id: Option<i64>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub sprint_id: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub before_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub after_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CommentRequest {
    pub body: DocNode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueLinkRequest {
    pub issue: String,
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct AttachRequest {
    #[ts(type = "number")]
    pub node_id: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct WatchRequest {
    pub watching: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct CreateSprintRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct UpdateSprintRequest {
    pub name: String,
    pub goal: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct StartSprintRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub goal: String,
    #[ts(type = "number")]
    pub starts_at: i64,
    #[ts(type = "number")]
    pub ends_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct CompleteSprintRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub move_to: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SaveFilterRequest {
    pub name: String,
    pub query: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct ShareFilterRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub user_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub group_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct BulkIssuesRequest {
    #[ts(type = "number[]")]
    pub ids: Vec<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<IssuePatchRequest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub status_id: Option<i64>,
    #[serde(default, with = "nullable", skip_serializing_if = "Option::is_none")]
    #[ts(type = "number | null")]
    pub sprint_id: Option<Option<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_label: Option<String>,
    #[serde(default)]
    pub delete: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BulkResult {
    #[ts(type = "number")]
    pub changed: i64,
    #[ts(type = "number")]
    pub failed: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueCreated {
    pub key: String,
    #[ts(type = "number")]
    pub id: i64,
}
