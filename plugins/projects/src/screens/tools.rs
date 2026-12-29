use std::collections::BTreeSet;

use acloud::prelude::*;

use super::{Frame, Panel};
use crate::access::Level;
use crate::code::sources::{self, SourceView};
use crate::dashboard::{DashboardView, GadgetData};
use crate::forms::{self, FormView};
use crate::issue::rows::IssueRow;
use crate::personal::Work;
use crate::planning::releases::ReleaseView;
use crate::planning::reports::Report;
use crate::planning::roadmap::Roadmap;
use crate::planning::setup::{self, BoardRef};
use crate::planning::sprints::SprintView;
use crate::project::config::{self, ConfigView, StatusView, TypeView};
use crate::project::directory::{self, ProjectView};
use crate::project::drawing::{self, Drawing};
use crate::project::members::{self, Person};
use crate::project::offers::{self, Crew, Offer};
use crate::project::sharing::{self, Shared};
use crate::project::workdays::DaysOff;
use crate::rules::{self, RuleView, RunView};
use crate::search::run::{self, IssuePage};
use crate::tables::Project;
use crate::transfer::run::ImportView;

pub const PAGE_ROWS: usize = 50;
const MOST_KEPT: usize = 50;

#[acloud::data]
pub struct Names {
    pub types: Vec<TypeView>,
    pub statuses: Vec<StatusView>,
}

#[acloud::view]
pub struct YourWork {
    pub frame: Frame,
    pub work: Work,
    pub names: Names,
}

#[acloud::data]
pub struct Found {
    pub q: String,
    pub offset: usize,
    pub page: IssuePage,
    pub error: Option<String>,
    pub exported: String,
    pub kept: Vec<i64>,
    pub staying: Vec<IssueRow>,
    pub unfit: Vec<i64>,
    pub offers: Vec<Offer>,
}

#[acloud::data]
pub struct Keeping {
    pub kept: Vec<i64>,
    pub staying: Vec<IssueRow>,
    pub offers: Vec<Offer>,
}

#[acloud::view]
pub struct ProjectIssues {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub people: Vec<Person>,
    pub found: Found,
    pub importing: Option<ImportView>,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct Search {
    pub frame: Frame,
    pub names: Names,
    pub crews: Vec<Crew>,
    pub found: Found,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct ProjectRoadmap {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub roadmap: Roadmap,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct ProjectReleases {
    pub frame: Frame,
    pub project: ProjectView,
    pub releases: Vec<ReleaseView>,
    pub people: Vec<Person>,
}

#[acloud::view]
pub struct ProjectReports {
    pub frame: Frame,
    pub project: ProjectView,
    pub report: Report,
    pub names: Names,
    pub kind: String,
    pub sprints: Vec<SprintView>,
    pub days: i64,
}

#[acloud::view]
pub struct Dashboard {
    pub frame: Frame,
    pub names: Names,
    pub gadgets: Vec<GadgetData>,
    pub dashboards: Vec<DashboardView>,
    pub chosen: Option<i64>,
    pub wall: bool,
}

#[acloud::view]
pub struct ProjectSettings {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub shared: Shared,
    pub boards: Vec<BoardRef>,
    pub rules: Vec<RuleView>,
    pub runs: Vec<RunView>,
    pub forms: Vec<FormView>,
    pub people: Vec<Person>,
    pub days_off: DaysOff,
    pub drawing: Drawing,
    pub sources: Vec<SourceView>,
    pub servers: Vec<String>,
}

pub fn names_of<'a>(rows: impl IntoIterator<Item = &'a IssueRow>) -> Result<Names> {
    let mut projects: Vec<i64> = rows.into_iter().map(|row| row.project_id).collect();
    projects.sort_unstable();
    projects.dedup();
    names_in(&projects)
}

pub fn names_in(projects: &[i64]) -> Result<Names> {
    Ok(Names {
        types: config::type_views(projects)?,
        statuses: config::status_views(projects)?,
    })
}

pub fn found(typed: &str, query: Result<String>, offset: usize) -> Result<Found> {
    let (page, error) = match query.and_then(|query| run::search(&query, offset, PAGE_ROWS)) {
        Ok(page) => (page, None),
        Err(error) if error.kind().status() < 500 => {
            let nothing = IssuePage {
                issues: Vec::new(),
                total: 0,
            };
            (nothing, Some(error.message().to_owned()))
        }
        Err(error) => return Err(error),
    };
    Ok(Found {
        q: typed.to_owned(),
        offset,
        page,
        error,
        exported: String::new(),
        kept: Vec::new(),
        staying: Vec::new(),
        unfit: Vec::new(),
        offers: Vec::new(),
    })
}

fn asked_to_keep(keep: &str) -> BTreeSet<i64> {
    let ids = keep.split('.').filter_map(|id| id.parse().ok());
    ids.take(MOST_KEPT).collect()
}

impl Keeping {
    pub fn of(project: i64, issues: &[IssueRow], keep: &str) -> Result<Self> {
        let asked = asked_to_keep(keep);
        let is_shown = |id: &i64| issues.iter().any(|row| row.id == *id);
        let away: Vec<i64> = asked.iter().filter(|id| !is_shown(id)).copied().collect();
        let mut staying = match away.is_empty() {
            true => Vec::new(),
            false => run::visible(&away)?,
        };
        staying.retain(|row| row.project_id == project);
        let is_held = |id: &i64| is_shown(id) || staying.iter().any(|row| row.id == *id);
        let kept = asked.into_iter().filter(is_held).collect();
        let offers = [offers::of(issues)?, offers::of(&staying)?].concat();
        Ok(Self {
            kept,
            staying,
            offers,
        })
    }
}

impl Found {
    pub fn rows(&self) -> Vec<IssueRow> {
        self.page
            .issues
            .iter()
            .chain(&self.staying)
            .cloned()
            .collect()
    }

    pub fn keeping(mut self, keep: &str, query: &str) -> Result<Self> {
        let asked = asked_to_keep(keep);
        let shown: Vec<i64> = self.page.issues.iter().map(|row| row.id).collect();
        let away = asked.iter().filter(|id| !shown.contains(id)).copied();
        let away: Vec<i64> = away.collect();
        if !away.is_empty() && self.error.is_none() {
            self.staying = run::visible(&away)?;
            let fitting = run::among(query, &self.staying)?;
            let ids = self.staying.iter().map(|row| row.id);
            self.unfit = ids.filter(|id| !fitting.contains(id)).collect();
        }
        let held = |id: &i64| shown.contains(id) || self.staying.iter().any(|row| row.id == *id);
        self.kept = asked.into_iter().filter(held).collect();
        self.offers = offers::of(&self.rows())?;
        Ok(self)
    }
}

pub fn settings(project: i64) -> Result<ProjectSettings> {
    crate::access::require(project, Level::Admin)?;
    let held = Project::get(Id::from(project))?;
    Ok(ProjectSettings {
        frame: super::frame()?,
        project: directory::led(project)?,
        config: config::full(project)?,
        shared: sharing::view(&held)?,
        boards: setup::list(project)?,
        rules: rules::list(project)?,
        runs: rules::runs(project)?,
        forms: forms::list(project)?,
        people: members::people_who_may(project, "", Level::Member)?,
        days_off: DaysOff::of(&held),
        drawing: drawing::of(&held),
        sources: sources::list(project)?,
        servers: rules::web::known()?,
    })
}
