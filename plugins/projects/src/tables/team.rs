use acloud::http::Json;
use acloud::prelude::*;

#[derive(Table)]
pub struct Team {
    pub id: Id,
    #[unique]
    pub name: String,
    #[person(stays)]
    pub people: Json<Vec<String>>,
    pub pace: Option<f64>,
    #[person(stays)]
    pub owner_id: Option<String>,
    pub created_at: i64,
}
