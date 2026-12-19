use serde_json::Value;
use sqlx::FromRow;

use crate::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    View = 1,
    Comment = 2,
    Edit = 3,
    Admin = 4,
}

impl Role {
    pub const fn rank(self) -> i32 {
        self as i32
    }

    pub const fn action(self) -> &'static str {
        match self {
            Self::View => crate::iam::catalogue::WIKI_VIEW,
            Self::Comment => crate::iam::catalogue::WIKI_COMMENT,
            Self::Edit => crate::iam::catalogue::WIKI_EDIT,
            Self::Admin => crate::iam::catalogue::WIKI_MANAGE,
        }
    }

    pub const fn from_rank(rank: i32) -> Option<Self> {
        match rank {
            1 => Some(Self::View),
            2 => Some(Self::Comment),
            3 => Some(Self::Edit),
            4 => Some(Self::Admin),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Comment => "comment",
            Self::Edit => "edit",
            Self::Admin => "admin",
        }
    }

    pub fn parse(name: &str) -> Result<Self, Error> {
        match name {
            "view" => Ok(Self::View),
            "comment" => Ok(Self::Comment),
            "edit" => Ok(Self::Edit),
            "admin" => Ok(Self::Admin),
            _ => Err(Error::invalid("role", "use view, comment, edit or admin")),
        }
    }
}

#[derive(Clone, Debug, FromRow)]
pub struct Space {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub description: String,
    pub emoji: String,
    pub color: String,
    pub kind: String,
    pub owner_id: i64,
    pub default_role: Option<i16>,
    pub home_page_id: Option<i64>,
    pub state: String,
    pub created_at: i64,
    pub role: i32,
    pub starred: bool,
    pub watching: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SpaceFields {
    pub key: String,
    pub name: String,
    pub description: String,
    pub emoji: String,
    pub color: String,
    pub default_role: Option<Role>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceStarter {
    Blank,
    Team,
    Knowledge,
    Project,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Grantee {
    User(i64),
    Group(i64),
}

#[derive(Clone, Debug, FromRow)]
pub struct GrantView {
    pub id: i64,
    pub user_id: Option<i64>,
    pub group_id: Option<i64>,
    pub name: String,
    pub role: i16,
}

#[derive(Clone, Debug, FromRow)]
pub struct PersonRef {
    pub id: i64,
    pub name: String,
}

#[derive(Clone, Debug, FromRow)]
pub struct PageNode {
    pub id: i64,
    pub space_id: i64,
    pub parent_id: Option<i64>,
    pub title: String,
    pub emoji: String,
    pub position: i64,
    pub has_children: bool,
    pub published: bool,
}

#[derive(Clone, Debug)]
pub struct PageView {
    pub id: i64,
    pub space_id: i64,
    pub parent_id: Option<i64>,
    pub title: String,
    pub emoji: String,
    pub cover: String,
    pub owner: PersonRef,
    pub state: String,
    pub role: i32,
    pub published: bool,
    pub version: i32,
    pub doc: Value,
    pub created_at: i64,
    pub last_editor: Option<PersonRef>,
    pub last_edited_at: Option<i64>,
    pub has_draft: bool,
    pub starred: bool,
    pub watching: bool,
    pub labels: Vec<String>,
    pub reactions: Vec<Reaction>,
    pub viewers: i64,
    pub restricted: bool,
    pub backlinks: Vec<PageNode>,
}

#[derive(Clone, Debug, FromRow)]
pub struct Reaction {
    pub emoji: String,
    pub count: i64,
    pub mine: bool,
}

#[derive(Clone, Debug)]
pub struct DraftState {
    pub title: String,
    pub doc: Value,
    pub base_number: i32,
    pub updated_at: i64,
    pub from_draft: bool,
    pub version: i32,
}

#[derive(Clone, Debug, FromRow)]
pub struct VersionInfo {
    pub number: i32,
    pub title: String,
    pub author_id: Option<i64>,
    pub author: Option<String>,
    pub created_at: i64,
    pub summary: String,
}

#[derive(Clone, Debug)]
pub struct VersionView {
    pub info: VersionInfo,
    pub doc: Value,
}

#[derive(Clone, Debug)]
pub struct NewComment {
    pub parent_id: Option<i64>,
    pub body: String,
    pub anchor: Option<Value>,
}

#[derive(Clone, Debug, FromRow)]
pub struct Comment {
    pub id: i64,
    pub page_id: i64,
    pub parent_id: Option<i64>,
    pub author_id: Option<i64>,
    pub author: Option<String>,
    pub body: String,
    pub anchor: Option<Value>,
    pub resolved_at: Option<i64>,
    pub resolved_by: Option<String>,
    pub created_at: i64,
    pub edited_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restriction {
    pub kind: String,
    pub user_id: Option<i64>,
    pub group_id: Option<i64>,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct RestrictionSet {
    pub view: Vec<Grantee>,
    pub edit: Vec<Grantee>,
}

#[derive(Clone, Debug, Default)]
pub struct HitFilter {
    pub space_id: Option<i64>,
    pub label: Option<String>,
    pub author_id: Option<i64>,
    pub since: Option<i64>,
}

#[derive(Clone, Debug, FromRow)]
pub struct Hit {
    pub id: i64,
    pub space_id: i64,
    pub space_key: String,
    pub space_name: String,
    pub title: String,
    pub emoji: String,
    pub excerpt: String,
    pub last_editor: Option<String>,
    pub last_edited_at: Option<i64>,
    pub rank: f32,
}

#[derive(Clone, Debug, FromRow)]
pub struct RecentPage {
    pub id: i64,
    pub space_id: i64,
    pub space_key: String,
    pub space_name: String,
    pub title: String,
    pub emoji: String,
    pub at: i64,
    pub editor: Option<String>,
}

#[derive(Clone, Debug, FromRow)]
pub struct TrashEntry {
    pub id: i64,
    pub title: String,
    pub emoji: String,
    pub state: String,
    pub state_at: i64,
}

#[derive(Clone, Debug)]
pub struct Template {
    pub id: String,
    pub title: String,
    pub emoji: String,
    pub description: String,
    pub doc: Value,
}

#[derive(Clone, Debug, FromRow)]
pub struct TemplateInfo {
    pub id: String,
    pub title: String,
    pub emoji: String,
    pub description: String,
    pub custom: bool,
}

#[derive(Clone, Debug, FromRow)]
pub struct Attachment {
    pub id: i64,
    pub page_id: i64,
    pub owner_id: Option<i64>,
    pub name: String,
    pub mime: String,
    pub size: i64,
    pub blob: String,
    pub created_at: i64,
}
