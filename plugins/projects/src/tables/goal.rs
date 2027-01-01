use acloud::prelude::*;

#[derive(Table)]
pub struct Goal {
    pub id: Id,
    pub name: String,
    pub description: String,
    pub state: String,
    #[person(stays)]
    pub owner_id: Option<String>,
    pub due_date: Option<String>,
    #[person(stays)]
    pub created_by: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Table)]
pub struct GoalNote {
    pub id: Id,
    #[index]
    #[references(Goal, on_delete = cascade)]
    pub goal_id: i64,
    #[person(stays)]
    pub user_id: String,
    pub at: i64,
    pub state: String,
    pub note: String,
}

#[derive(Table)]
#[table(unique(goal_id, issue_id))]
pub struct GoalWork {
    pub id: Id,
    #[references(Goal, on_delete = cascade)]
    pub goal_id: i64,
    #[index]
    #[references(Issue, on_delete = cascade)]
    pub issue_id: i64,
}
