use acloud::prelude::*;

#[derive(Table)]
#[table(unique(issue_id, kind, reference))]
pub struct CodeItem {
    pub id: Id,
    #[references(Issue, on_delete = cascade)]
    pub issue_id: i64,
    pub kind: String,
    #[index]
    pub reference: String,
    pub title: String,
    pub url: String,
    pub state: String,
    #[person(stays)]
    pub author: String,
    pub at: i64,
}

#[derive(Table)]
#[table(unique(project_id, kind))]
pub struct CodeSource {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project_id: i64,
    pub kind: String,
    pub repository: String,
    pub page: String,
    pub opened_at: i64,
    pub heard_at: Option<i64>,
}

#[derive(Table)]
#[table(unique(project_id, repository, hash, parent))]
pub struct CodeStep {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project_id: i64,
    pub repository: String,
    pub hash: String,
    pub parent: String,
}

#[derive(Table)]
#[table(unique(project_id, place, hash))]
pub struct CodeDelivery {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project_id: i64,
    pub place: String,
    pub hash: String,
    pub at: i64,
}
