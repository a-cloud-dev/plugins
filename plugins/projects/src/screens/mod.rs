mod bodies;
mod planning;
mod routes;
mod tools;

use acloud::pages::{Answer, redirect};
use acloud::prelude::*;

use crate::issue::detail::Detail;
use crate::planning::board::{Backlog, Board};
use crate::project::config::{self, ConfigView};
use crate::project::directory::{self, ProjectView};
use crate::project::members::{self, Person};
use crate::search::filters::{self, FilterView};
use crate::{access, issue};

#[acloud::data]
pub struct Frame {
    pub me: String,
    pub projects: Vec<ProjectView>,
    pub filters: Vec<FilterView>,
}

#[acloud::data]
pub struct Panel {
    pub me: String,
    pub detail: Detail,
    pub project: ProjectView,
    pub config: ConfigView,
    pub people: Vec<Person>,
}

#[acloud::view]
pub struct Directory {
    pub frame: Frame,
    pub found: Vec<ProjectView>,
    pub q: String,
    pub archived: bool,
}

#[acloud::view]
pub struct ProjectBoard {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub board: Board,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct ProjectBacklog {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub backlog: Backlog,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct ProjectIssue {
    pub frame: Frame,
    pub project: ProjectView,
    pub panel: Panel,
}

fn frame() -> Result<Frame> {
    Ok(Frame {
        me: access::person(),
        projects: directory::list("", false)?,
        filters: filters::list()?,
    })
}

fn panel(project: i64, key: &str) -> Result<Panel> {
    let id = issue::by_key(key)?;
    let loaded = issue::load(id, access::Level::Viewer)?;
    if loaded.project.id.get() != project {
        return Err(crate::fail::not_found());
    }
    crate::issue::detail::viewed(id)?;
    Ok(Panel {
        me: access::person(),
        detail: crate::issue::detail::of(&loaded)?,
        project: directory::view(project)?,
        config: config::view(project)?,
        people: members::people_who_may(project, "", access::Level::Member)?,
    })
}

fn beside(project: i64, key: &str) -> Result<Option<Panel>> {
    (!key.is_empty()).then(|| panel(project, key)).transpose()
}

fn return_to(path: &str) -> Result<Answer> {
    if path.starts_with('/') && !path.starts_with("//") {
        Ok(redirect(path))
    } else {
        Err(crate::fail::not_found())
    }
}
