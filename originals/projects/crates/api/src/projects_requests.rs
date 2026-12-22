use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

use crate::projects::*;
use crate::projects_issue_requests::*;
use crate::projects_more::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct WorklogRequest {
    pub minutes: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worked_on: Option<String>,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct IssueImportRequest {
    pub csv: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectRequest {
    pub key: String,
    pub name: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub lead_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub lead_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMemberRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub user_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(type = "number")]
    pub group_id: Option<i64>,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ProjectStarRequest {
    pub starred: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct ColumnRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wip_limit: Option<i32>,
    #[ts(type = "number[]")]
    pub status_ids: Vec<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum ProjectConfigChange {
    #[serde(rename_all = "camelCase")]
    AddStatus { name: String, category: String },
    #[serde(rename_all = "camelCase")]
    RenameStatus {
        #[ts(type = "number")]
        id: i64,
        name: String,
        category: String,
    },
    #[serde(rename_all = "camelCase")]
    DeleteStatus {
        #[ts(type = "number")]
        id: i64,
    },
    #[serde(rename_all = "camelCase")]
    AddTransition {
        name: String,
        #[ts(type = "number | null")]
        from_status_id: Option<i64>,
        #[ts(type = "number")]
        to_status_id: i64,
    },
    #[serde(rename_all = "camelCase")]
    RemoveTransition {
        #[ts(type = "number")]
        id: i64,
    },
    #[serde(rename_all = "camelCase")]
    SetColumns { columns: Vec<ColumnRequest> },
    #[serde(rename_all = "camelCase")]
    AddType {
        name: String,
        icon: String,
        color: String,
        level: i32,
    },
    #[serde(rename_all = "camelCase")]
    DeleteType {
        #[ts(type = "number")]
        id: i64,
    },
    #[serde(rename_all = "camelCase")]
    AddComponent { name: String },
    #[serde(rename_all = "camelCase")]
    DeleteComponent {
        #[ts(type = "number")]
        id: i64,
    },
    #[serde(rename_all = "camelCase")]
    AddVersion {
        name: String,
        release_date: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    ReleaseVersion {
        #[ts(type = "number")]
        id: i64,
        released: bool,
    },
    #[serde(rename_all = "camelCase")]
    DeleteVersion {
        #[ts(type = "number")]
        id: i64,
    },
    #[serde(rename_all = "camelCase")]
    UpdateVersion {
        #[ts(type = "number")]
        id: i64,
        name: String,
        start_date: Option<String>,
        release_date: Option<String>,
        description: String,
    },
    #[serde(rename_all = "camelCase")]
    ArchiveVersion {
        #[ts(type = "number")]
        id: i64,
        archived: bool,
    },
    #[serde(rename_all = "camelCase")]
    AddField {
        name: String,
        kind: String,
        options: Vec<String>,
    },
    #[serde(rename_all = "camelCase")]
    DeleteField {
        #[ts(type = "number")]
        id: i64,
    },
}

pub fn export_projects_types(config: &Config) -> Result<(), ExportError> {
    ProjectView::export_all(config)?;
    ProjectConfigView::export_all(config)?;
    IssueDetailView::export_all(config)?;
    BoardView::export_all(config)?;
    BacklogView::export_all(config)?;
    IssuePage::export_all(config)?;
    IssueSearchHits::export_all(config)?;
    IssueFilterView::export_all(config)?;
    IssueFilterShareView::export_all(config)?;
    IssueNoticeView::export_all(config)?;
    ProjectWorkView::export_all(config)?;
    ProjectReportView::export_all(config)?;
    MentionPerson::export_all(config)?;
    MemberGroup::export_all(config)?;
    IssueImportRequest::export_all(config)?;
    ProjectRuleView::export_all(config)?;
    GadgetView::export_all(config)?;
    ReleaseView::export_all(config)?;
    EpicProgress::export_all(config)?;
    WorklogView::export_all(config)?;
    WorklogRequest::export_all(config)?;
    GadgetBucket::export_all(config)?;
    GadgetDataView::export_all(config)?;
    NewGadgetRequest::export_all(config)?;
    NewProjectRuleRequest::export_all(config)?;
    IssueImportFailure::export_all(config)?;
    IssueImportResult::export_all(config)?;
    MemberCandidates::export_all(config)?;
    CreateProjectRequest::export_all(config)?;
    UpdateProjectRequest::export_all(config)?;
    ProjectMemberRequest::export_all(config)?;
    ProjectStarRequest::export_all(config)?;
    ProjectConfigChange::export_all(config)?;
    CreateIssueRequest::export_all(config)?;
    IssuePatchRequest::export_all(config)?;
    MoveIssueRequest::export_all(config)?;
    CommentRequest::export_all(config)?;
    IssueLinkRequest::export_all(config)?;
    AttachRequest::export_all(config)?;
    WatchRequest::export_all(config)?;
    CreateSprintRequest::export_all(config)?;
    UpdateSprintRequest::export_all(config)?;
    StartSprintRequest::export_all(config)?;
    CompleteSprintRequest::export_all(config)?;
    SaveFilterRequest::export_all(config)?;
    ShareFilterRequest::export_all(config)?;
    BulkIssuesRequest::export_all(config)?;
    BulkResult::export_all(config)?;
    IssueCreated::export_all(config)?;
    SprintView::export_all(config)?;
    Ok(())
}
