use acloud::prelude::*;

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    Unknown,
    There,
    Other,
    Missing,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub keys: Vec<(String, State)>,
    pub spf: State,
    pub spf_text: String,
    pub dmarc: State,
    pub host: State,
}

#[derive(Table)]
pub struct Signer {
    pub id: Id,
    #[unique]
    pub name: String,
    pub made_at: Timestamp,
}

#[derive(Table)]
pub struct Zone {
    pub id: Id,
    #[unique]
    pub domain: String,
    pub key: String,
    pub since: Option<Timestamp>,
    pub seen_at: Option<Timestamp>,
    pub gone_at: Option<Timestamp>,
    pub stopped_at: Option<Timestamp>,
    pub found: Json<Found>,
    pub checked_at: Option<Timestamp>,
    pub due_at: Timestamp,
}
