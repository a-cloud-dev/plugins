use acloud::prelude::*;

use crate::access::Role;

#[data]
pub struct FromFiles {
    pub file: String,
    #[serde(default)]
    pub folder: String,
}

#[data]
pub struct PdfInput {
    #[serde(default)]
    pub folder: Option<String>,
}

#[data]
pub struct Words {
    #[serde(default)]
    pub q: String,
}

#[data]
pub struct At {
    #[serde(default)]
    pub shares: bool,
    #[serde(default)]
    pub unpack: Option<Id>,
    #[serde(default)]
    pub left: usize,
    #[serde(default)]
    pub fetches: bool,
    #[serde(default)]
    pub file: Option<Id>,
    #[serde(default)]
    pub remark: Option<Id>,
    #[serde(default)]
    pub past: Option<Id>,
    #[serde(default)]
    pub pages: bool,
}

#[data]
pub struct NewInput {
    pub title: String,
    pub template: String,
}

#[data]
pub struct On {
    pub on: bool,
}

#[data]
pub struct PathInput {
    pub path: String,
    #[serde(default)]
    pub folder: bool,
    #[serde(default)]
    pub text: String,
}

#[data]
pub struct FolderInput {
    #[serde(default)]
    pub folder: String,
}

#[data]
pub struct TagsInput {
    pub tags: Vec<String>,
}

#[data]
pub struct OwnerInput {
    pub id: String,
}

#[data]
pub struct ShareInput {
    pub id: String,
    #[serde(default)]
    pub role: Option<Role>,
}

#[data]
pub struct SaveInput {
    #[serde(default)]
    pub wrote: bool,
}

#[data]
pub struct KeepInput {
    #[serde(default)]
    pub anyway: bool,
}

#[data]
pub struct Before {
    #[serde(default)]
    pub before: Option<i32>,
    #[serde(default)]
    pub named: bool,
}

#[data]
pub struct Own {
    #[serde(default)]
    pub own: bool,
}

#[data]
pub struct LabelInput {
    pub label: String,
    #[serde(default)]
    pub version: Option<Id>,
}

#[data]
pub struct RestoreInput {
    pub version: Id,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub anyway: bool,
}

#[data]
pub struct PartQuery {
    #[serde(default)]
    pub part: i32,
}

#[data]
pub struct TextQuery {
    pub path: String,
    #[serde(default)]
    pub part: i32,
}
