use acloud::prelude::*;

#[derive(Table)]
pub struct WebLink {
    pub id: Id,
    #[index]
    #[references(Issue, on_delete = cascade)]
    pub issue_id: Option<i64>,
    #[index]
    #[references(FixVersion, on_delete = cascade)]
    pub version_id: Option<i64>,
    #[index]
    #[references(Project, on_delete = cascade)]
    pub project_id: Option<i64>,
    pub title: String,
    pub url: String,
    #[person(stays)]
    pub created_by: String,
    pub created_at: i64,
}
