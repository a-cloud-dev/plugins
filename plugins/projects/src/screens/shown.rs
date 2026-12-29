use acloud::pages::{Answer, Presentation, redirect, show};
use acloud::prelude::*;

use crate::access::Level;
use crate::dashboard;
use crate::fail;
use crate::issue::{self, attach, picks};
use crate::personal;
use crate::planning::reports::ReportAsked;
use crate::planning::{backlog, board, lean, releases, reports, setup};
use crate::project::boards;
use crate::project::directory::{self, resolve};
use crate::project::{config, members, offers};
use crate::screens::bodies::*;
use crate::screens::tools::{self, Dashboard, Keeping, ProjectIssues, ProjectReleases};
use crate::screens::tools::{ProjectReports, ProjectRoadmap, Search, YourWork};
use crate::screens::{
    CreateOptions, IssueGone, Panel, beside, beside_any, followed, followed_open, frame, with_files,
};
use crate::screens::{Directory, ProjectBacklog, ProjectBoard, ProjectBoardSetup, ProjectIssue};
use crate::search;
use crate::search::filters;
use crate::signals;
use crate::transfer::{export, run};

pub fn home() -> Result<Answer> {
    let work = personal::work()?;
    let names = tools::names_of(work.assigned.iter().chain(&work.recent).chain(&work.due))?;
    let frame = frame()?;
    let projects = frame.projects.clone();
    let screen = show(&YourWork { frame, work, names })?;
    Ok(followed_open(screen, &projects))
}

pub fn search_issues(query: &Asked) -> Result<Answer> {
    let wanted = search::read(&query.q);
    let panel = beside_any(&query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let mut found =
        tools::found(&query.q, Ok(wanted.clone()), query.offset)?.keeping(&query.keep, &wanted)?;
    found.exported = export::name(&query.export).to_owned();
    let screen = show(&Search {
        frame: frame()?,
        names: tools::names_of(&found.rows())?,
        crews: offers::crews(&found.rows())?,
        found,
        panel,
    })?;
    let screen = with_files(screen, issue)?;
    match query.export.as_str() {
        "" => Ok(screen),
        _ => Ok(screen.file(
            export::name(&query.export),
            &export::file(&query.export, &wanted)?,
            Presentation::Download,
        )),
    }
}

pub fn search_filter(id: i64) -> Result<Answer> {
    let filter = filters::open(id)?.ok_or_else(fail::not_found)?;
    search_issues(&Asked {
        q: filter.query,
        offset: 0,
        issue: String::new(),
        export: String::new(),
        keep: String::new(),
    })
}

pub fn list_issues(project: &str, query: &Asked) -> Result<Answer> {
    let id = resolve(project)?;
    let panel = beside(id, &query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let project = directory::view(id)?;
    let key = project.key.clone();
    let wanted = || search::within(&key, &search::read(&query.q));
    let mut found = tools::found(&query.q, wanted(), query.offset)?;
    if found.error.is_none() {
        found = found.keeping(&query.keep, &wanted()?)?;
    }
    found.exported = export::name(&query.export).to_owned();
    let screen = show(&ProjectIssues {
        frame: frame()?,
        config: config::view(id)?,
        people: members::people_who_may(id, "", Level::Member)?,
        found,
        importing: run::shown(id, project.role)?,
        panel,
        project,
    })?;
    let screen = with_files(screen, issue)?;
    match query.export.as_str() {
        "" => Ok(followed(screen, &[id])),
        _ => Ok(screen.file(
            export::name(&query.export),
            &export::file(&query.export, &wanted()?)?,
            Presentation::Download,
        )),
    }
}

pub fn show_roadmap(project: &str, query: &Open) -> Result<Answer> {
    let id = resolve(project)?;
    let panel = beside(id, &query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let screen = show(&ProjectRoadmap {
        frame: frame()?,
        project: directory::view(id)?,
        config: config::view(id)?,
        roadmap: crate::planning::roadmap::of(&[id])?,
        panel,
    })?;
    with_files(followed(screen, &[id]), issue)
}

pub fn show_releases(project: &str) -> Result<Answer> {
    let id = resolve(project)?;
    let screen = show(&ProjectReleases {
        frame: frame()?,
        project: directory::view(id)?,
        releases: releases::list(&[id])?,
        people: members::people_who_may(id, "", Level::Member)?,
    })?;
    Ok(followed(screen, &[id]))
}

pub fn show_reports(project: &str, query: &Range) -> Result<Answer> {
    let id = resolve(project)?;
    let days = query.days.unwrap_or(30).clamp(7, 180);
    let project = directory::view(id)?;
    let kind = match query.kind.as_str() {
        "" if project.kind == "scrum" => "burndown",
        "" => "flow",
        kind => kind,
    };
    let asked = ReportAsked {
        kind: kind.to_owned(),
        sprint: query.sprint,
        days,
    };
    let screen = show(&ProjectReports {
        frame: frame()?,
        project,
        report: reports::report(id, &asked)?,
        names: tools::names_in(&[id])?,
        kind: asked.kind,
        sprints: reports::begun(id)?,
        days,
    })?;
    Ok(followed(screen, &[id]))
}

pub fn show_settings(project: &str) -> Result<Answer> {
    let id = resolve(project)?;
    let screen = show(&tools::settings(id)?)?;
    Ok(followed(screen, &[id]))
}

pub fn show_dashboard(wanted: Option<i64>, wall: bool) -> Result<Answer> {
    let dashboards = dashboard::all()?;
    let chosen = dashboard::chosen(&dashboards, wanted)?;
    let gadgets = dashboard::gadgets(chosen)?;
    let frame = frame()?;
    let projects = frame.projects.clone();
    let screen = show(&Dashboard {
        frame,
        names: tools::names_of(gadgets.iter().flat_map(|g| &g.found.issues))?,
        gadgets,
        dashboards,
        chosen,
        wall,
    })?;
    Ok(followed_open(screen, &projects))
}

pub fn projects(query: &Listing) -> Result<Answer> {
    let archived = query.archived == "true";
    show(&Directory {
        frame: frame()?,
        found: directory::list(&query.q, archived)?,
        forms: crate::forms::offered(&query.q)?,
        q: query.q.clone(),
        archived,
    })
}

pub fn show_board(project: &str, query: &BoardOpen) -> Result<Answer> {
    let id = resolve(project)?;
    let panel = beside_any(&query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let quick = query.quick.split('.').filter_map(|at| at.parse().ok());
    let asked = board::Asked {
        board: query.board,
        quick: quick.collect(),
        most: board::MOST_ON_PAGE,
    };
    let screen = show(&ProjectBoard {
        frame: frame()?,
        project: directory::view(id)?,
        config: config::view(id)?,
        boards: setup::list(id)?,
        board: lean::board(board::board(id, &asked)?)?,
        quick: asked.quick,
        only: query.only.clone(),
        panel,
    })?;
    with_files(followed(screen, &[id]), issue)
}

pub fn board_setup(project: &str, board: i64) -> Result<Answer> {
    let id = resolve(project)?;
    let (found, _) = crate::access::project(id, Level::Admin)?;
    let held = boards::one(id, Some(board))?;
    let mut config = config::view(id)?;
    config.columns = setup::columns(&held, &found)?;
    show(&ProjectBoardSetup {
        frame: frame()?,
        project: directory::view(id)?,
        config,
        is_main: boards::main(id)?.id == held.id,
        board: setup::view(&held),
    })
}

fn moved(key: &str, to: &str) -> Result<Answer> {
    let found = issue::find_by_key(key)?.ok_or_else(crate::fail::not_found)?;
    Ok(redirect(signals::path(to, found.0.number)))
}

fn gone(id: i64, key: &str) -> Result<Answer> {
    show(&IssueGone {
        frame: frame()?,
        project: directory::view(id)?,
        issue: key.chars().take(20).collect(),
    })
}

pub fn show_issue(project: &str, key: &str, pack: bool) -> Result<Answer> {
    let id = match resolve(project) {
        Ok(id) => id,
        Err(error) => {
            let (_, now) = issue::find_by_key(key)?.ok_or(error)?;
            return moved(key, &now.key);
        }
    };
    let Some(open) = beside(id, key)? else {
        return match issue::find_by_key(key)? {
            Some((_, now)) if now.id.get() != id => moved(key, &now.key),
            _ => gone(id, key),
        };
    };
    let issue = open.detail.issue.id;
    let screen = show(&ProjectIssue {
        frame: frame()?,
        project: directory::view(id)?,
        panel: open,
        packed: pack,
    })?;
    let screen = attach::with_files(screen, issue)?;
    if pack {
        return attach::packed(screen, issue, key);
    }
    Ok(followed(screen, &[id]))
}

pub fn backlog_of(project: &str, query: &BacklogOpen) -> Result<Answer> {
    let id = resolve(project)?;
    let panel = beside(id, &query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let held = backlog::backlog(id, query.into())?;
    let screen = show(&ProjectBacklog {
        frame: frame()?,
        project: directory::view(id)?,
        config: config::view(id)?,
        backlog: lean::backlog(&held)?,
        keeping: Keeping::of(id, &held.issues, &query.keep)?,
        people: members::people_who_may(id, "", Level::Member)?,
        panel,
    })?;
    with_files(followed(screen, &[id]), issue)
}

pub fn create_options(project: &str) -> Result<Answer> {
    let id = resolve(project)?;
    let found = config::view(id)?;
    acloud::pages::data(&CreateOptions {
        epics: picks::epics(Some(id))?,
        labels: picks::labels(id)?,
        sprints: found.sprints,
        me: crate::access::person(),
        types: found.types,
        fields: found.fields,
        components: found.components,
        versions: found.versions,
        security: found.security,
        people: members::people_who_may(id, "", Level::Member)?,
    })
}
