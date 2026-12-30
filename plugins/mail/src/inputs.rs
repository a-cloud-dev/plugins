use acloud::prelude::*;

#[data]
#[derive(Clone, Default)]
pub struct MailQuery {
    #[serde(default)]
    pub r#in: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub open: String,
    #[serde(default)]
    pub show: String,
    #[serde(default)]
    pub files: String,
    #[serde(default)]
    pub unread: String,
    #[serde(default)]
    pub compose: String,
    #[serde(default)]
    pub after: String,
}

#[data]
pub struct AllInput {
    pub act: String,
    #[serde(default)]
    pub value: String,
    pub place: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub unread: bool,
    #[serde(default)]
    pub after: Option<String>,
}

#[data]
pub struct AllDone {
    pub changed: u32,
    pub next: Option<String>,
    pub rest: bool,
}

#[data]
pub struct Unlabelled {
    pub rest: bool,
}

#[data]
pub struct EmptyInput {
    pub place: String,
}

#[data]
pub struct Emptied {
    pub complete: bool,
}

#[data]
pub struct CancelInput {
    pub submission: String,
}

#[data]
pub struct Cancelled {
    pub draft: String,
}

#[data]
pub struct LineQuery {
    #[serde(default)]
    pub line: String,
}

#[data]
pub struct TextQuery {
    #[serde(default)]
    pub text: String,
}

#[data]
pub struct NameInput {
    pub name: String,
}

#[data]
pub struct BlockInput {
    pub address: String,
    pub on: bool,
}

#[data]
pub struct LeaveInput {
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub address: String,
}

#[data]
pub struct AddressInput {
    pub address: String,
}

#[data]
pub struct CodeInput {
    pub code: String,
}

#[data]
pub struct SwitchInput {
    pub on: bool,
}

#[data]
pub struct ApplyInput {
    #[serde(default)]
    pub after: Option<String>,
}

#[data]
pub struct PeekInput {
    pub message: String,
    pub index: u32,
}

#[data]
pub struct RespondInput {
    pub message: String,
    pub index: u32,
    pub answer: String,
}

#[data]
pub struct KeepInput {
    pub message: String,
    pub files: Vec<u32>,
    pub folder: String,
}

#[data]
pub struct ChosenInput {
    pub id: String,
    #[serde(default)]
    pub people: Vec<String>,
}

#[data]
pub struct MessageInput {
    pub message: String,
}

#[data]
pub struct TabQuery {
    #[serde(default)]
    pub tab: String,
}

#[data]
pub struct SearchedInput {
    pub words: String,
}
