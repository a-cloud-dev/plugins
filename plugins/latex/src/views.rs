use acloud::pages::{Answer, redirect};
use acloud::prelude::*;

use crate::access::Role;
use crate::people::Sharing;
use crate::tables::Project;
use crate::{drive, entries, history, projects, remarks};

#[acloud::view]
pub struct Projects {
    pub query: String,
    pub has_code: bool,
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
    pub has_code: bool,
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

pub fn to(project: &Project) -> Answer {
    redirect(format!("/projects/{}", project.id))
}

pub fn brought(project: &Project, left_out: usize) -> Answer {
    if left_out == 0 {
        return to(project);
    }
    redirect(format!("/projects/{}?left={left_out}", project.id))
}
