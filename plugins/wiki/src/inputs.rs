use acloud::prelude::*;
use acloud::serde_json::Value;

#[data]
pub struct SpaceQuery {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub archived: bool,
}

#[data]
pub struct Asked {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub near: String,
}

#[data]
pub struct PlaceQuery {
    #[serde(default)]
    pub q: String,
    pub near: Option<Id>,
    pub moving: Option<Id>,
}

#[data]
pub struct Compare {
    pub show: Option<i32>,
    pub from: Option<i32>,
    pub to: Option<i32>,
}

#[data]
pub struct On {
    pub on: bool,
}

#[data]
pub struct DayInput {
    pub at: Timestamp,
}

#[data]
pub struct ReactionInput {
    pub emoji: String,
    pub on: bool,
}

#[data]
pub struct StateInput {
    pub state: String,
}

#[data]
pub struct LookInput {
    pub emoji: String,
    pub cover: String,
}

#[data]
pub struct CoverInput {
    pub at: i32,
}

#[data]
pub struct LabelInput {
    pub labels: Vec<String>,
}

#[data]
pub struct DraftInput {
    pub title: String,
    pub doc: Value,
    #[serde(default)]
    pub base: Option<i32>,
    #[serde(default)]
    pub since: Option<Timestamp>,
    #[serde(default)]
    pub force: bool,
}

#[data]
pub struct PublishInput {
    pub title: String,
    pub doc: Value,
    #[serde(default)]
    pub expected: Option<i32>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub quiet: bool,
}

#[data]
pub struct BodyInput {
    pub body: Value,
}

#[data]
pub struct KeyInput {
    pub key: String,
}

#[data]
pub struct Saved {
    pub saved_at: Timestamp,
}

#[data]
pub struct PartyHit {
    pub kind: String,
    pub id: String,
    pub name: String,
}

#[data]
pub struct TemplateChoice {
    pub template: String,
    #[serde(default)]
    pub values: crate::gaps::Values,
    #[serde(default)]
    pub language: String,
}

#[data]
#[derive(Default)]
pub struct Spoken {
    #[serde(default)]
    pub language: String,
}

#[data]
pub struct PlanInput {
    pub at: Timestamp,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub quiet: bool,
}

#[data]
pub struct ExportInput {
    pub form: String,
}

#[data]
pub struct Older {
    #[serde(default)]
    pub older: i64,
}

#[data]
pub struct PageQuery {
    #[serde(default)]
    pub comments: bool,
}

#[data]
pub struct TogetherInput {
    pub room: Id,
    pub title: Option<String>,
    pub doc: Option<Value>,
}

#[data]
pub struct RoomInput {
    pub room: Id,
    pub reach: Option<i64>,
    pub title: Option<String>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub quiet: bool,
}

#[data]
pub struct RoomQuery {
    pub room: Id,
}
