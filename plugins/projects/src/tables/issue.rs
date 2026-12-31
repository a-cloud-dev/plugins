use acloud::blobs::Blob;
use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

#[derive(Table)]
pub struct Issue {
    pub id: Id,
    pub project_id: i64,
    pub number: i64,
    #[index]
    pub type_id: i64,
    pub summary: String,
    pub description: Option<Json<Value>>,
    pub description_text: String,
    pub status_id: i64,
    pub resolution: Option<String>,
    pub priority: i32,
    #[person(stays)]
    pub assignee_id: Option<String>,
    #[person(stays)]
    pub reporter_id: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub points: Option<f64>,
    pub original_estimate: Option<i32>,
    pub remaining_estimate: Option<i32>,
    pub parent_id: Option<i64>,
    pub sprint_id: Option<i64>,
    pub rank: String,
    pub labels: Json<Vec<String>>,
    pub created_at: i64,
    pub updated_at: i64,
    pub resolved_at: Option<i64>,
    pub flagged_at: Option<i64>,
    pub archived_at: Option<i64>,
    #[index]
    #[references(SecurityLevel)]
    pub security_id: Option<i64>,
    #[index]
    #[references(Team)]
    pub team_id: Option<i64>,
    #[index]
    pub old_key: Option<String>,
}

#[derive(Table)]
pub struct IssueComponent {
    pub id: Id,
    pub issue_id: i64,
    pub component_id: i64,
}

#[derive(Table)]
pub struct IssueVersion {
    pub id: Id,
    pub issue_id: i64,
    pub version_id: i64,
}

#[derive(Table)]
#[table(unique(issue_id, version_id))]
pub struct IssueAffected {
    pub id: Id,
    #[references(Issue, on_delete = cascade)]
    pub issue_id: i64,
    #[index]
    #[references(FixVersion, on_delete = cascade)]
    pub version_id: i64,
}

#[derive(Table)]
pub struct IssueValue {
    pub id: Id,
    pub issue_id: i64,
    pub field_id: i64,
    pub value: Json<Value>,
}

#[derive(Table)]
pub struct IssueLink {
    pub id: Id,
    pub from_id: i64,
    pub to_id: i64,
    pub kind: String,
}

#[derive(Table)]
pub struct Watcher {
    pub id: Id,
    pub issue_id: i64,
    #[person(goes)]
    pub user_id: String,
}

#[derive(Table, Clone)]
pub struct Attachment {
    pub id: Id,
    pub issue_id: i64,
    pub file: Json<Blob>,
    #[person(stays)]
    pub added_by: String,
    pub created_at: i64,
}

#[derive(Table)]
pub struct Comment {
    pub id: Id,
    pub issue_id: i64,
    #[person(stays)]
    pub author_id: String,
    pub body: Json<Value>,
    pub body_text: String,
    pub created_at: i64,
    pub edited_at: Option<i64>,
    pub audience: Option<i32>,
    pub answers_id: Option<i64>,
    pub imported: bool,
}

#[derive(Table)]
#[table(unique(comment_id, user_id, sign))]
pub struct Reaction {
    pub id: Id,
    #[references(Comment, on_delete = cascade)]
    pub comment_id: i64,
    #[person(goes)]
    pub user_id: String,
    pub sign: String,
}

#[derive(Table)]
pub struct Activity {
    pub id: Id,
    pub issue_id: i64,
    #[person(stays)]
    pub actor_id: String,
    pub at: i64,
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

#[derive(Table)]
pub struct StatusLog {
    pub id: Id,
    pub issue_id: i64,
    pub status_id: i64,
    pub category: String,
    pub at: i64,
}

#[derive(Table)]
pub struct Worklog {
    pub id: Id,
    pub issue_id: i64,
    #[person(stays)]
    pub user_id: String,
    pub minutes: i32,
    #[index]
    pub worked_on: String,
    pub note: String,
    pub created_at: i64,
}

#[derive(Table)]
#[table(unique(issue_id, user_id))]
pub struct Vote {
    pub id: Id,
    #[references(Issue, on_delete = cascade)]
    pub issue_id: i64,
    #[person(goes)]
    pub user_id: String,
}

#[derive(Table)]
#[table(unique(project_id, number))]
pub struct FormerKey {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project_id: i64,
    pub number: i64,
    #[references(Issue, on_delete = cascade)]
    pub issue_id: i64,
}
