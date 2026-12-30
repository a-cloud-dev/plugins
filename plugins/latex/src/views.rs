use acloud::pages::{Answer, redirect};
use acloud::prelude::*;

use crate::access::Role;
use crate::people::{Sharing, wrote};
use crate::projects::Came;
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
    pub shares: bool,
    pub unpack: Option<Id>,
    pub fetches: bool,
    pub has_doi: bool,
    pub has_code: bool,
    pub has_zotero: bool,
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

pub fn brought(came: &Came) -> Answer {
    let mut told = Vec::new();
    if came.left_out > 0 && !came.fetches {
        told.push(format!("left={}", came.left_out));
    }
    if let Some(waiting) = came.waiting {
        told.push(format!("unpack={waiting}"));
    }
    if came.fetches {
        told.push("fetches=true".to_owned());
    }
    match told.is_empty() {
        true => to(&came.project),
        false => redirect(format!("/projects/{}?{}", came.project.id, told.join("&"))),
    }
}

pub fn written(id: Id) -> Result<Answer> {
    wrote(id)?;
    Ok(acloud::pages::done())
}
