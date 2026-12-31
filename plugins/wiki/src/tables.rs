use acloud::prelude::*;
use acloud::serde_json::Value;

pub use crate::transfer::tables::{NewTransfer, NewTransferItem, Transfer, TransferItem};

#[acloud::resource("view", "comment", "edit", "delete", "share")]
#[derive(Table)]
pub struct Space {
    pub id: Id,
    #[unique]
    pub key: String,
    pub name: String,
    pub description: String,
    pub emoji: String,
    pub colour: String,
    pub kind: String,
    #[index]
    #[person(stays)]
    pub owner: String,
    pub home_page: Option<i64>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Table)]
#[table(
    index(space, parent, position),
    index(state, edited_at),
    index(owner, state),
    index(space, is_post, posted_at)
)]
pub struct WikiPage {
    pub id: Id,
    #[references(Space, on_delete = cascade)]
    pub space: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub parent: Option<Id>,
    pub position: i64,
    pub title: String,
    pub emoji: String,
    pub cover: String,
    #[person(stays)]
    pub owner: String,
    pub state: String,
    pub state_at: Option<Timestamp>,
    pub published: Option<i32>,
    pub excerpt: String,
    #[person(stays)]
    pub editor: Option<String>,
    pub edited_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub is_post: bool,
    pub posted_at: Option<Timestamp>,
    pub cover_at: Option<i32>,
}

#[derive(Table)]
#[table(unique(page, number))]
pub struct PageVersion {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    pub number: i32,
    pub title: String,
    pub doc: Json<Value>,
    #[person(stays)]
    pub author: String,
    pub created_at: Timestamp,
    pub summary: String,
}

#[derive(Table)]
#[table(unique(page, person))]
pub struct AccessRequest {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub words: String,
    pub asked_at: Timestamp,
    pub is_open: bool,
}

#[derive(Table)]
#[table(unique(version, person))]
pub struct VersionAuthor {
    pub id: Id,
    #[references(PageVersion, on_delete = cascade)]
    pub version: Id,
    #[person(goes)]
    pub person: String,
}

#[derive(Table)]
#[table(unique(page, person))]
pub struct Draft {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub title: String,
    pub doc: Json<Value>,
    pub base_number: i32,
    pub updated_at: Timestamp,
    pub publish_at: Option<Timestamp>,
    #[person(stays)]
    pub writers: Option<Json<Vec<String>>>,
    pub discarded_at: Option<Timestamp>,
}

#[derive(Table)]
#[table(unique(source, target))]
pub struct PageLink {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub source: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub target: Id,
}

#[derive(Table)]
#[table(unique(page, label))]
pub struct PageLabel {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[index]
    pub label: String,
}

#[derive(Table)]
pub struct PageText {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[unique]
    pub page: Id,
    pub body: String,
}

#[derive(Table)]
#[table(unique(page, letter, titled))]
pub struct PageWords {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[index]
    pub letter: String,
    pub titled: bool,
    pub words: String,
}

#[derive(Table)]
#[table(unique(page, person, emoji))]
pub struct Reaction {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[person(goes)]
    pub person: String,
    pub emoji: String,
    #[index]
    pub created_at: Option<Timestamp>,
}

#[derive(Table)]
#[table(unique(page, person, kind), index(person, kind))]
pub struct PageMark {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[person(goes)]
    pub person: String,
    pub kind: String,
    pub created_at: Timestamp,
}

#[derive(Table)]
#[table(unique(space, person, kind), index(person, kind))]
pub struct SpaceMark {
    pub id: Id,
    #[references(Space, on_delete = cascade)]
    pub space: Id,
    #[person(goes)]
    pub person: String,
    pub kind: String,
    pub created_at: Timestamp,
}

#[derive(Table)]
pub struct Daily {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
}

#[derive(Table)]
#[table(unique(person, other))]
pub struct Follow {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    #[person(goes)]
    pub other: String,
}

#[derive(Table)]
#[table(unique(page, person), index(person, visited_at))]
pub struct Visit {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[person(goes)]
    pub person: String,
    pub visited_at: Timestamp,
    pub visits: i32,
}

#[derive(Table)]
pub struct Comment {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub page: Id,
    #[references(Comment, on_delete = cascade)]
    #[index]
    pub parent: Option<Id>,
    #[person(stays)]
    pub author: String,
    pub body: Json<Value>,
    pub quote: Option<String>,
    pub block: Option<String>,
    pub resolved_at: Option<Timestamp>,
    #[person(stays)]
    pub resolved_by: Option<String>,
    #[index]
    pub created_at: Timestamp,
    pub edited_at: Option<Timestamp>,
    pub origin: Option<String>,
    pub said: Option<String>,
    pub words: Option<String>,
    #[index]
    pub deleted_at: Option<Timestamp>,
    #[person(stays)]
    pub deleted_by: Option<String>,
}

#[derive(Table)]
#[table(unique(comment, person, emoji))]
pub struct CommentReaction {
    pub id: Id,
    #[references(Comment, on_delete = cascade)]
    pub comment: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub emoji: String,
}

#[acloud::resource("view", "edit", "delete", "share")]
#[derive(Table)]
#[table(unique(page, kind))]
pub struct Restriction {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    pub kind: String,
}

#[derive(Table)]
pub struct RestrictionMember {
    pub id: Id,
    #[references(Restriction, on_delete = cascade)]
    #[index]
    pub restriction: Id,
    pub grantee_kind: String,
    #[person(stays)]
    pub grantee: String,
}

#[derive(Table)]
#[table(unique(page, restriction))]
pub struct Guard {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    #[references(Restriction, on_delete = cascade)]
    #[index]
    pub restriction: Id,
    pub kind: String,
}

#[derive(Table)]
pub struct Template {
    pub id: Id,
    #[references(Space, on_delete = cascade)]
    #[index]
    pub space: Id,
    #[person(stays)]
    pub owner: String,
    pub title: String,
    pub emoji: String,
    pub description: String,
    pub doc: Json<Value>,
    pub created_at: Timestamp,
    pub labels: Option<Json<Vec<String>>>,
    pub shared_at: Option<Timestamp>,
}

#[derive(Table)]
pub struct Attachment {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub page: Id,
    #[person(stays)]
    pub owner: String,
    pub name: String,
    pub media_type: String,
    pub size: i64,
    #[index]
    pub blob: String,
    pub created_at: Timestamp,
    pub newest: Option<Id>,
    #[index]
    pub deleted_at: Option<Timestamp>,
}

#[derive(Table)]
pub struct Tick {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub page: Id,
    pub version: i32,
    pub text: String,
    pub is_done: bool,
    #[person(stays)]
    pub person: String,
    pub created_at: Timestamp,
}

#[derive(Table)]
pub struct CoverPicture {
    pub id: Id,
    #[unique]
    pub colour: String,
    pub blob: String,
}

#[derive(Table)]
#[table(index(person, is_done), index(page, item))]
pub struct Task {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    pub page: Id,
    pub item: i32,
    pub text: String,
    #[person(stays)]
    pub person: Option<String>,
    pub due: Option<String>,
    pub is_done: bool,
}

#[derive(Table)]
pub struct PageStatus {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[unique]
    pub page: Id,
    pub text: String,
    pub colour: String,
}
