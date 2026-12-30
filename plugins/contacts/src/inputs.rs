use acloud::prelude::*;

use crate::list::ListQuery;

#[data]
pub struct IdsInput {
    pub ids: Vec<Id>,
    #[serde(default)]
    pub step: String,
}

#[data]
pub struct StarInput {
    pub ids: Vec<Id>,
    pub on: bool,
    #[serde(default)]
    pub step: String,
}

#[data]
pub struct DetailInput {
    pub id: Id,
    pub address: String,
    #[serde(default)]
    pub label: String,
}

#[data]
#[derive(Clone)]
pub struct LabelsInput {
    pub ids: Vec<Id>,
    #[serde(default)]
    pub add: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
    #[serde(default)]
    pub step: String,
}

#[data]
#[derive(Clone)]
pub struct MoveInput {
    pub ids: Vec<Id>,
    pub book: String,
    #[serde(default)]
    pub copy: bool,
    #[serde(default)]
    pub step: String,
}

#[data]
pub struct ManyInput {
    pub text: String,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub labels: Vec<String>,
}

#[data]
pub struct NameInput {
    pub name: String,
}

#[data]
#[derive(Clone)]
pub struct RenameInput {
    pub from: String,
    pub name: String,
    #[serde(default)]
    pub step: String,
}

#[data]
#[derive(Clone)]
pub struct LabelGone {
    pub name: String,
    #[serde(default)]
    pub contacts: bool,
    #[serde(default)]
    pub step: String,
}

#[data]
pub struct ImportInput {
    #[serde(default)]
    pub file: String,
}

#[data]
pub struct FolderInput {
    pub folder: String,
}

#[data]
pub struct MergeQuery {
    #[serde(default)]
    pub page: i64,
    #[serde(default)]
    pub of: String,
}

#[data]
#[derive(Default)]
pub struct Place {
    #[serde(default)]
    pub ids: Vec<Id>,
    #[serde(default)]
    pub after: Option<Id>,
}

#[data]
pub struct StepInput {
    pub step: String,
    #[serde(default)]
    pub again: String,
    #[serde(flatten)]
    pub place: Place,
}

#[data]
pub struct TimeInput {
    pub at: Timestamp,
    #[serde(default)]
    pub step: String,
    #[serde(flatten)]
    pub place: Place,
}

#[data]
pub struct BinInput {
    pub ids: Option<Vec<Id>>,
}

#[data]
pub struct PageQuery {
    #[serde(default)]
    pub page: i64,
}

#[data]
pub struct IdsQuery {
    #[serde(default)]
    pub ids: String,
}

#[data]
pub struct AddressQuery {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub ids: String,
}

impl AddressQuery {
    pub fn ids(&self) -> Vec<Id> {
        numbers(&self.ids)
    }
}

pub fn numbers(list: &str) -> Vec<Id> {
    let found = list.split(',').filter_map(|id| id.parse::<i64>().ok());
    found.map(Id::from).collect()
}

#[data]
pub struct TextQuery {
    #[serde(default)]
    pub q: String,
}

#[data]
pub struct KeyQuery {
    pub book: String,
    pub uid: String,
}

#[data]
pub struct NewQuery {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub picture: String,
}

#[data]
pub struct DirectoryQuery {
    #[serde(default)]
    pub q: String,
}

#[data]
pub struct PictureQuery {
    #[serde(default)]
    pub picture: String,
}

#[data]
#[derive(Default)]
pub struct ExchangeQuery {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub book: String,
}

#[data]
pub struct PrintQuery {
    #[serde(default)]
    pub ids: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub view: String,
    #[serde(default)]
    pub page: i64,
}

impl PrintQuery {
    pub fn ids(&self) -> Vec<Id> {
        numbers(&self.ids)
    }

    pub fn list(&self) -> ListQuery {
        ListQuery {
            q: self.q.clone(),
            label: self.label.clone(),
            book: self.book.clone(),
            view: self.view.clone(),
            page: self.page,
        }
    }
}

#[data]
#[derive(Default)]
pub struct AgainInput {
    #[serde(default)]
    pub step: String,
    #[serde(default)]
    pub of: String,
}
