use acloud::prelude::*;

#[acloud::resource(
    "view",
    "comment",
    "edit",
    "delete",
    "share",
    live(read = "view", write = "edit")
)]
#[derive(Table)]
#[table(index(trashed_at, changed_at))]
pub struct Project {
    pub id: Id,
    pub title: String,
    pub main: String,
    pub program: String,
    pub language: String,
    #[index]
    #[person(stays)]
    pub owner: String,
    pub created_at: Timestamp,
    pub changed_at: Timestamp,
    #[person(stays)]
    pub changed_by: String,
    pub trashed_at: Option<Timestamp>,
    pub saved: i64,
    #[person(stays)]
    pub writers: Json<Vec<String>>,
    pub is_template: Option<bool>,
}

#[derive(Table)]
#[table(unique(project, path))]
pub struct Entry {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub path: String,
    pub kind: String,
    pub body: String,
    pub blob: Option<String>,
    #[index]
    pub linked: Option<String>,
    pub media_type: String,
    pub size: i64,
    pub changed_at: Timestamp,
}

#[derive(Table)]
#[table(unique(project, digest))]
pub struct Content {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub digest: String,
    pub body: String,
}

#[derive(Table)]
#[table(unique(project, number))]
pub struct Version {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub number: i32,
    pub label: String,
    pub reason: String,
    #[person(stays)]
    pub people: Json<Vec<String>>,
    pub made_at: Timestamp,
    pub main: String,
    pub program: String,
    pub kept: Json<Vec<Kept>>,
}

#[data]
#[derive(Clone, PartialEq, Eq)]
pub struct Kept {
    pub path: String,
    pub kind: String,
    pub content: Option<Id>,
    pub blob: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linked: Option<String>,
    pub media_type: String,
    pub size: i64,
}

#[derive(Table)]
#[table(index(project, state))]
pub struct Remark {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    #[references(Entry, on_delete = cascade)]
    #[index]
    pub entry: Option<Id>,
    #[references(Remark, on_delete = cascade)]
    #[index]
    pub parent: Option<Id>,
    pub gone_from: Option<String>,
    pub kind: String,
    #[person(stays)]
    pub author: String,
    pub body: String,
    pub put: String,
    pub quote: String,
    pub from_at: i32,
    pub to_at: i32,
    pub state: String,
    #[person(stays)]
    pub closed_by: Option<String>,
    pub created_at: Timestamp,
    pub changed_at: Option<Timestamp>,
}

#[derive(Table)]
#[table(unique(remark, person))]
pub struct Mentioned {
    pub id: Id,
    #[references(Remark, on_delete = cascade)]
    pub remark: Id,
    #[person(goes)]
    pub person: String,
}

#[derive(Table)]
#[table(unique(person, project))]
pub struct Shelf {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub starred: bool,
    pub archived: Option<bool>,
    pub tags: Option<Json<Vec<String>>>,
    pub opened_at: Option<Timestamp>,
}

#[derive(Table)]
pub struct Habit {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub is_rich: bool,
}

#[derive(Table)]
#[table(unique(project, entry))]
pub struct Findable {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub entry: Option<Id>,
    pub title: String,
    pub changed_at: Timestamp,
    pub pieces: i32,
}

#[derive(Table)]
#[table(unique(project, person))]
pub struct KeptPdf {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    #[person(goes)]
    pub person: String,
    pub file: String,
    pub name: String,
}

#[derive(Table)]
#[table(unique(project, person))]
pub struct Wish {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    #[person(goes)]
    pub person: String,
    pub at: Timestamp,
}

#[derive(Table)]
pub struct Library {
    pub id: Id,
    #[unique]
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub source: String,
    pub name: String,
    pub at: Timestamp,
}

#[derive(Table)]
pub struct Mirror {
    pub id: Id,
    #[unique]
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub kind: String,
    pub page: String,
    pub branch: String,
    pub head: String,
    pub at: Option<Timestamp>,
}

#[derive(Table)]
#[table(unique(project, path))]
pub struct Mirrored {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project: Id,
    pub path: String,
    pub theirs: String,
    pub ours: String,
    pub content: Option<Id>,
}

#[derive(Table)]
pub struct Stored {
    pub id: Id,
    #[unique]
    pub blob: String,
}
