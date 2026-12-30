use acloud::prelude::*;

use crate::access::Role;
use crate::people::Sharing;
use crate::{drive, entries, history, projects, remarks};

#[acloud::view]
pub struct Projects {
    pub query: String,
    pub projects: Vec<projects::Listed>,
}

#[acloud::view]
pub struct Desk {
    pub id: Id,
    pub title: String,
    pub main: String,
    pub program: String,
    pub language: String,
    pub trashed: bool,
    pub role: Role,
    pub me: String,
    pub saved: i64,
    pub left_out: usize,
    pub is_template: bool,
    pub has_doi: bool,
    pub file: Option<Id>,
    pub remark: Option<Id>,
    pub kept_pdf: Option<drive::InFiles>,
    pub is_rich: bool,
    pub only_pages: bool,
    pub past: Vec<String>,
    pub entries: Vec<entries::Shown>,
    pub remarks: Vec<remarks::Said>,
    pub sharing: Option<Sharing>,
}

#[acloud::view]
pub struct Open {
    pub file: String,
    pub name: String,
}

#[data]
pub struct Past {
    pub versions: Vec<history::Moment>,
}
