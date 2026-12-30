#[acloud::data]
pub struct Words {
    pub q: String,
}

#[acloud::data]
pub struct BusyAsked {
    pub people: String,
    pub from: i64,
    pub to: i64,
    pub event: Option<String>,
    pub at: Option<i64>,
}

#[acloud::data]
pub struct Shown {
    pub shown: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct UndoAsked {
    pub change_id: String,
}

#[acloud::data]
pub struct OfGroup {
    pub group: String,
}
