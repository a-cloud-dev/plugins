mod ahead;
mod bodies;
mod code;
mod forms;
mod moving;
mod plan;
mod planning;
pub mod release;
mod routes;
mod shown;
mod teams;
mod tools;

use acloud::pages::{Answer, redirect};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::issue::detail::Detail;
use crate::issue::picks::ParentChoice;
use crate::planning::setup::{BoardRef, BoardView};
use crate::planning::sprints::SprintView;
use crate::project::config::{self, ConfigView, TypeView};
use crate::project::directory::{self, ProjectView};
use crate::project::members::{self, Person};
use crate::search::filters::{self, FilterView};
use crate::tables::Project;
use crate::{access, issue};

#[acloud::data]
pub struct Frame {
    pub me: String,
    pub projects: Vec<ProjectView>,
    pub filters: Vec<FilterView>,
    pub keys: bool,
}

#[acloud::data]
pub struct CreateOptions {
    pub epics: Vec<ParentChoice>,
    pub labels: Vec<String>,
    pub sprints: Vec<SprintView>,
    pub me: String,
    pub types: Vec<TypeView>,
    pub fields: Vec<config::FieldView>,
    pub components: Vec<config::ComponentView>,
    pub versions: Vec<config::VersionView>,
    pub people: Vec<Person>,
    pub security: Vec<config::SecurityView>,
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
    pub forms: Vec<crate::forms::Offered>,
    pub q: String,
    pub archived: bool,
}

#[acloud::view]
pub struct ProjectBoard {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub boards: Vec<BoardRef>,
    pub board: Value,
    pub quick: Vec<usize>,
    pub only: String,
    pub panel: Option<Panel>,
}

#[acloud::view]
#[serde(rename_all = "camelCase")]
pub struct ProjectBoardSetup {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub board: BoardView,
    pub is_main: bool,
}

#[acloud::view]
pub struct ProjectBacklog {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub backlog: Value,
    pub keeping: tools::Keeping,
    pub people: Vec<Person>,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct ProjectIssue {
    pub frame: Frame,
    pub project: ProjectView,
    pub panel: Panel,
    pub packed: bool,
}

#[acloud::view]
pub struct IssueGone {
    pub frame: Frame,
    pub project: ProjectView,
    pub issue: String,
}

#[acloud::data]
pub struct IssueOpen {
    #[serde(default)]
    pub pack: bool,
}

fn frame() -> Result<Frame> {
    Ok(Frame {
        me: access::person(),
        projects: directory::open()?,
        filters: filters::list()?,
        keys: crate::keys::are_on()?,
    })
}

fn panel(within: Option<i64>, key: &str) -> Result<Panel> {
    let (issue, of_project) = issue::find_by_key(key)?.ok_or_else(crate::fail::not_found)?;
    let project = of_project.id.get();
    if within.is_some_and(|id| id != project) {
        return Err(crate::fail::not_found());
    }
    crate::issue::detail::viewed(issue.id.get())?;
    let loaded = issue::Loaded {
        issue,
        project: of_project,
    };
    Ok(Panel {
        me: access::person(),
        detail: crate::issue::detail::of(&loaded)?,
        project: directory::view(project)?,
        config: config::view(project)?,
        people: members::people_who_may(project, "", access::Level::Member)?,
    })
}

impl Panel {
    fn issue(open: Option<&Self>) -> Option<i64> {
        open.map(|panel| panel.detail.issue.id)
    }
}

fn opened(within: Option<i64>, key: &str) -> Result<Option<Panel>> {
    if key.is_empty() {
        return Ok(None);
    }
    match panel(within, key) {
        Err(error) if error.kind() == acloud::ErrorKind::NotFound => Ok(None),
        found => found.map(Some),
    }
}

fn beside(project: i64, key: &str) -> Result<Option<Panel>> {
    opened(Some(project), key)
}

fn beside_any(key: &str) -> Result<Option<Panel>> {
    opened(None, key)
}

const MOST_FOLLOWED: usize = 20;

fn followed(screen: Answer, projects: &[i64]) -> Answer {
    projects
        .iter()
        .take(MOST_FOLLOWED)
        .fold(screen, |screen, id| screen.watch(&Project::item(*id), &[]))
}

fn followed_open(screen: Answer, frame: &[ProjectView]) -> Answer {
    let open: Vec<i64> = frame
        .iter()
        .filter(|project| !project.archived)
        .map(|project| project.id)
        .collect();
    followed(screen, &open)
}

fn with_files(screen: Answer, issue: Option<i64>) -> Result<Answer> {
    match issue {
        Some(issue) => issue::attach::with_files(screen, issue),
        None => Ok(screen),
    }
}

fn return_to(path: &str) -> Result<Answer> {
    if path.starts_with('/') && !path.starts_with("//") {
        Ok(redirect(path))
    } else {
        Err(crate::fail::not_found())
    }
}
