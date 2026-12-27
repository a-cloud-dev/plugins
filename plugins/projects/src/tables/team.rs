use acloud::http::Json;
use acloud::prelude::*;

#[derive(Table)]
pub struct Team {
    pub id: Id,
    #[unique]
    pub name: String,
    pub people: Json<Vec<String>>,
    pub pace: Option<f64>,
    pub owner_id: Option<String>,
    pub created_at: i64,
}
