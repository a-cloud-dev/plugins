macro_rules! seen {
    ($issue:literal, $sight:literal) => {
        concat!(
            " AND (",
            $issue,
            ".\"security_id\" IS NULL OR ",
            $issue,
            ".\"reporter_id\" = ",
            $sight,
            " ->> 'me' OR ",
            $issue,
            ".\"assignee_id\" = ",
            $sight,
            " ->> 'me' OR ",
            $issue,
            ".\"security_id\" IN (SELECT cast(jsonb_array_elements_text(",
            $sight,
            " -> 'open') AS bigint)))"
        )
    };
}

use std::cell::RefCell;

use acloud::db::Table;
use acloud::serde_json::json;
use acloud::sharing::{self, Grantee};
use acloud::{Id, Result, me};

use crate::tables::Project;
use crate::{fail, once, own, secrecy};

pub const VIEW: &[&str] = &["view"];
pub const EDIT: &[&str] = &["view", "edit"];
pub const ALL: &[&str] = &["view", "edit", "administer", "delete", "share"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Viewer = 1,
    Member = 2,
    Admin = 3,
}

impl Level {
    pub fn actions(self) -> &'static [&'static str] {
        match self {
            Self::Viewer => VIEW,
            Self::Member => EDIT,
            Self::Admin => ALL,
        }
    }

    pub fn action(self) -> &'static str {
        match self {
            Self::Viewer => "view",
            Self::Member => "edit",
            Self::Admin => "administer",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Viewer => "viewer",
            Self::Member => "member",
            Self::Admin => "admin",
        }
    }

    pub fn parse(word: &str) -> Result<Self> {
        match word {
            "viewer" => Ok(Self::Viewer),
            "member" => Ok(Self::Member),
            "admin" => Ok(Self::Admin),
            _ => Err(fail::invalid(
                "Choose viewer, member or admin.",
                "Bitte Betrachter, Mitglied oder Administrator wählen.",
            )),
        }
    }

    pub fn of_actions(actions: &[String]) -> Option<Self> {
        let has = |action: &str| actions.iter().any(|a| a == action);
        [Self::Admin, Self::Member, Self::Viewer]
            .into_iter()
            .find(|level| level.actions().iter().all(|a| has(a)))
    }
}

pub fn level(project: i64) -> Result<Option<Level>> {
    if once::active() {
        return Ok(Visible::load()?.level(project));
    }
    let item = Project::item(project);
    if !item.can("view")? {
        return Ok(None);
    }
    Ok(Some(if item.can("administer")? {
        Level::Admin
    } else if item.can("edit")? {
        Level::Member
    } else {
        Level::Viewer
    }))
}

pub fn require(project: i64, need: Level) -> Result<Level> {
    let Some(found) = level(project)? else {
        return Err(fail::not_found());
    };
    if found >= need {
        return Ok(found);
    }
    Err(match need {
        Level::Admin => fail::denied(
            "Only project administrators may do this.",
            "Das dürfen nur Projektadministratoren.",
        ),
        _ => fail::denied(
            "Your role in this project is read-only.",
            "Deine Rolle in diesem Projekt erlaubt nur Lesen.",
        ),
    })
}

pub fn project(id: i64, need: Level) -> Result<(Project, Level)> {
    let level = require(id, need)?;
    let found = once::of(format!("project:{id}"), || {
        let held = own::held().and_then(|own| own.projects.into_iter().find(|p| p.id.get() == id));
        held.map_or_else(|| Project::get(Id::from(id)), Ok)
    })?;
    Ok((found, level))
}

#[derive(Clone)]
pub struct Visible {
    pub ids: Vec<i64>,
    pub levels: Vec<(i64, Level)>,
    pub open: Vec<i64>,
}

impl Visible {
    pub fn load() -> Result<Self> {
        once::of("visible".to_owned(), Self::read)
    }

    fn read() -> Result<Self> {
        let held = sharing::accessible("project", "view")?;
        let levels: Vec<(i64, Level)> = held
            .iter()
            .filter_map(|h| Some((h.id.parse().ok()?, Level::of_actions(&h.actions)?)))
            .collect();
        let ids: Vec<i64> = levels.iter().map(|(id, _)| *id).collect();
        if once::active() {
            own::load(&ids)?;
        }
        Ok(Self {
            open: secrecy::open(&levels, &ids)?,
            ids,
            levels,
        })
    }

    pub fn level(&self, project: i64) -> Option<Level> {
        self.levels
            .iter()
            .find(|(id, _)| *id == project)
            .map(|(_, level)| *level)
    }

    pub fn parameter(&self) -> acloud::http::Json<acloud::serde_json::Value> {
        acloud::http::Json(json!(self.ids))
    }

    pub fn sight(&self) -> acloud::http::Json<acloud::serde_json::Value> {
        self.sight_of(None)
    }

    pub fn sight_of(
        &self,
        only: Option<Vec<i64>>,
    ) -> acloud::http::Json<acloud::serde_json::Value> {
        let within = |id: &&i64| only.as_ref().is_none_or(|only| only.contains(*id));
        let ids: Vec<&i64> = self.ids.iter().filter(within).collect();
        acloud::http::Json(json!({"projects": ids, "open": self.open, "me": person()}))
    }
}

pub fn sight() -> Result<acloud::http::Json<acloud::serde_json::Value>> {
    Ok(Visible::load()?.sight())
}

pub fn may(project: i64, person: &str, level: Level) -> Result<bool> {
    let found = Project::item(project).who_may(level.action(), &[person.to_owned()])?;
    Ok(!found.is_empty())
}

pub fn level_of(project: i64, person: &str) -> Result<Option<Level>> {
    if !may(project, person, Level::Viewer)? {
        return Ok(None);
    }
    for level in [Level::Admin, Level::Member] {
        if may(project, person, level)? {
            return Ok(Some(level));
        }
    }
    Ok(Some(Level::Viewer))
}

thread_local! {
    static ACTING: RefCell<Option<String>> = const { RefCell::new(None) };
    static CAUSE: RefCell<String> = const { RefCell::new(String::new()) };
}

fn myself() -> Result<String> {
    let found = me()?;
    crate::names::known(&found.id, &found.name);
    Ok(found.id)
}

pub fn person() -> String {
    ACTING
        .with_borrow(Clone::clone)
        .or_else(|| once::of("me".to_owned(), myself).ok())
        .unwrap_or_default()
}

pub fn is_acting() -> bool {
    ACTING.with_borrow(Option::is_some)
}

pub fn acting_as<T>(person: &str, work: impl FnOnce() -> T) -> T {
    let before = ACTING.replace(Some(person.to_owned()));
    let result = work();
    ACTING.set(before);
    result
}

pub fn is_cause(person: &str) -> bool {
    CAUSE.with_borrow(|cause| cause == person)
}

pub fn caused_by<T>(person: &str, work: impl FnOnce() -> T) -> T {
    let before = CAUSE.replace(person.to_owned());
    let result = work();
    CAUSE.set(before);
    result
}

pub fn party(grantee: &Grantee) -> (Option<String>, Option<String>) {
    let user = match grantee {
        Grantee::User(id) => Some(id.clone()),
        _ => None,
    };
    let group = match grantee {
        Grantee::Group(id) => Some(id.clone()),
        _ => None,
    };
    (user, group)
}

pub fn is_everyone(grantee: &Grantee) -> bool {
    party(grantee) == (None, None)
}

pub fn grantee(user: Option<String>, group: Option<String>) -> Result<Grantee> {
    match (user, group) {
        (Some(user), None) => Ok(Grantee::User(user)),
        (None, Some(group)) => Ok(Grantee::Group(group)),
        _ => Err(fail::invalid(
            "Name a person or a group.",
            "Bitte eine Person oder eine Gruppe angeben.",
        )),
    }
}
