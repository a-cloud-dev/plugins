use acloud::http::Json;
use acloud::prelude::*;

use crate::access::{self, Level, Visible};
use crate::issue::history::Changes;
use crate::project::config;
use crate::tables::{Activity, Issue, IssueType, NewSecurityLevel, Project, SecurityLevel};
use crate::{fail, input, signals};

const MOST_PEOPLE: usize = 100;
const SUBTASK: i32 = 2;

#[acloud::data]
pub struct LevelInput {
    #[serde(default)]
    pub id: Option<i64>,
    pub name: String,
    #[serde(default)]
    pub least: Option<i32>,
    #[serde(default)]
    pub people: Vec<String>,
    #[serde(default)]
    pub standard: bool,
}

pub fn of_projects(projects: &[i64]) -> Result<Vec<SecurityLevel>> {
    if let Some(own) = crate::own::held() {
        let of_these = |level: &SecurityLevel| projects.contains(&level.project_id);
        return Ok(own.levels.into_iter().filter(of_these).collect());
    }
    SecurityLevel::query()
        .filter(SecurityLevel::PROJECT_ID.is_in(projects.iter().copied()))
        .order_by("name")
        .all()
}

fn admits(level: &SecurityLevel, person: &str, role: Option<Level>) -> bool {
    level.people.iter().any(|held| held == person)
        || level
            .least
            .is_some_and(|least| role.is_some_and(|role| role as i32 >= least))
}

pub fn open(roles: &[(i64, Level)], projects: &[i64]) -> Result<Vec<i64>> {
    if projects.is_empty() {
        return Ok(Vec::new());
    }
    let person = access::person();
    let role = |project: i64| roles.iter().find(|(id, _)| *id == project).map(|r| r.1);
    Ok(of_projects(projects)?
        .into_iter()
        .filter(|level| admits(level, &person, role(level.project_id)))
        .map(|level| level.id.get())
        .collect())
}

fn is_own(issue: &Issue, person: &str) -> bool {
    [&issue.reporter_id, &issue.assignee_id]
        .into_iter()
        .any(|held| held.as_deref() == Some(person))
}

pub fn sees(issue: &Issue) -> Result<bool> {
    let Some(level) = issue.security_id else {
        return Ok(true);
    };
    Ok(access::is_acting()
        || is_own(issue, &access::person())
        || Visible::load()?.open.contains(&level))
}

fn is_hidden(key: &str) -> Result<bool> {
    let Some((prefix, number)) = crate::issue::parse_key(key) else {
        return Ok(false);
    };
    let Some(project) = Project::query().filter(Project::KEY.eq(prefix)).first()? else {
        return Ok(false);
    };
    let issue = Issue::query()
        .filter(Issue::PROJECT_ID.eq(project.id.get()))
        .filter(Issue::NUMBER.eq(number))
        .first()?;
    match issue {
        Some(issue) => Ok(access::level(issue.project_id)?.is_none() || !sees(&issue)?),
        None => Ok(false),
    }
}

pub fn without_hidden_links(changes: Vec<Activity>) -> Result<Vec<Activity>> {
    let mut kept = Vec::new();
    for change in changes {
        let told = change.new_value.as_ref().or(change.old_value.as_ref());
        let key = told.and_then(|text| text.split(' ').next_back());
        let hidden = change.field == "link" && key.map_or(Ok(false), is_hidden)?;
        if !hidden {
            kept.push(change);
        }
    }
    Ok(kept)
}

pub fn visible(mut issues: Vec<Issue>) -> Result<Vec<Issue>> {
    let sight = Visible::load()?;
    let person = access::person();
    issues.retain(|issue| {
        issue
            .security_id
            .is_none_or(|level| is_own(issue, &person) || sight.open.contains(&level))
    });
    Ok(issues)
}

pub fn may_see(issue: &Issue, person: &str) -> Result<bool> {
    if !access::may(issue.project_id, person, Level::Viewer)? {
        return Ok(false);
    }
    let Some(level) = issue.security_id else {
        return Ok(true);
    };
    if is_own(issue, person) {
        return Ok(true);
    }
    let level = SecurityLevel::get(Id::from(level))?;
    if admits(&level, person, None) {
        return Ok(true);
    }
    match level.least {
        Some(3) => access::may(issue.project_id, person, Level::Admin),
        Some(_) => access::may(issue.project_id, person, Level::Member),
        None => Ok(false),
    }
}

pub fn only_who_see(issue: &Issue, people: Vec<String>) -> Result<Vec<String>> {
    if issue.security_id.is_none() {
        return Ok(people);
    }
    let mut kept = Vec::new();
    for person in people {
        if may_see(issue, &person)? {
            kept.push(person);
        }
    }
    Ok(kept)
}

pub fn level_of(project: i64, id: i64) -> Result<SecurityLevel> {
    SecurityLevel::find(Id::from(id))?
        .filter(|level| level.project_id == project)
        .ok_or_else(|| fail::invalid("Unknown security level.", "Unbekannte Sicherheitsstufe."))
}

fn is_subtask(kind: i64) -> Result<bool> {
    Ok(IssueType::get(Id::from(kind))?.level == SUBTASK)
}

fn of_parent(kind: i64, parent: Option<i64>) -> Result<Option<Option<i64>>> {
    match parent {
        Some(parent) if is_subtask(kind)? => Ok(Some(Issue::get(Id::from(parent))?.security_id)),
        _ => Ok(None),
    }
}

pub fn at_birth(
    project: i64,
    (kind, parent): (i64, Option<i64>),
    wanted: Option<Option<i64>>,
) -> Result<Option<i64>> {
    if let Some(inherited) = of_parent(kind, parent)? {
        return Ok(inherited);
    }
    match wanted {
        Some(Some(id)) => Ok(Some(level_of(project, id)?.id.get())),
        Some(None) => Ok(None),
        None => Ok(of_projects(&[project])?
            .into_iter()
            .find(|level| level.standard)
            .map(|level| level.id.get())),
    }
}

fn name_of(level: Option<i64>) -> Result<Option<String>> {
    match level {
        Some(id) => Ok(SecurityLevel::find(Id::from(id))?.map(|level| level.name)),
        None => Ok(None),
    }
}

pub fn change(issue: &mut Issue, wanted: Option<Option<i64>>, changes: &mut Changes) -> Result<()> {
    let to = match of_parent(issue.type_id, issue.parent_id)? {
        Some(inherited) if wanted.is_some_and(|wanted| wanted != inherited) => {
            return Err(fail::invalid(
                "A subtask has the security level of its parent.",
                "Eine Unteraufgabe hat die Sicherheitsstufe ihres Elternvorgangs.",
            ));
        }
        Some(inherited) => inherited,
        None => match wanted {
            Some(Some(id)) => Some(level_of(issue.project_id, id)?.id.get()),
            Some(None) => None,
            None => return Ok(()),
        },
    };
    if to != issue.security_id {
        changes.note("security", name_of(issue.security_id)?, name_of(to)?);
        issue.security_id = to;
    }
    Ok(())
}

pub fn still_seen(issue: &Issue) -> Result<()> {
    if sees(issue)? {
        return Ok(());
    }
    Err(fail::invalid(
        "After this change you could no longer see the issue yourself.",
        "Nach dieser Änderung könntest du den Vorgang selbst nicht mehr sehen.",
    ))
}

pub fn pass_on(issue: &Issue, key: &str) -> Result<()> {
    for mut child in crate::issue::archive::below(issue)? {
        if child.security_id != issue.security_id {
            child.security_id = issue.security_id;
            let child = child.update()?;
            hush(&child)?;
            signals::issue_changed(&child, key)?;
        }
    }
    hush(issue)
}

fn hush(issue: &Issue) -> Result<()> {
    match issue.security_id {
        Some(_) => acloud::notifications::withdraw(issue),
        None => Ok(()),
    }
}

pub fn same_in(issue: &Issue, target: i64) -> Result<Option<i64>> {
    let Some(name) = name_of(issue.security_id)? else {
        return Ok(None);
    };
    let there = of_projects(&[target])?;
    let found = there
        .iter()
        .find(|level| level.name.eq_ignore_ascii_case(&name));
    found.map(|level| Some(level.id.get())).ok_or_else(|| {
        fail::invalid(
            "The other project has no security level of this name.",
            "Das andere Projekt hat keine Sicherheitsstufe mit diesem Namen.",
        )
    })
}

fn checked(project: i64, wanted: &LevelInput) -> Result<Vec<String>> {
    let known = matches!(wanted.least, None | Some(2 | 3));
    if !known || wanted.people.len() > MOST_PEOPLE {
        return Err(fail::invalid(
            "Choose members or administrators, and at most 100 people.",
            "Bitte Mitglieder oder Administratoren wählen und höchstens 100 Personen.",
        ));
    }
    if wanted.least.is_none() && wanted.people.is_empty() {
        return Err(fail::invalid(
            "Choose who may see these issues.",
            "Bitte wählen, wer diese Vorgänge sehen darf.",
        ));
    }
    for person in &wanted.people {
        if !access::may(project, person, Level::Viewer)? {
            return Err(fail::invalid(
                "This person cannot see the project.",
                "Diese Person kann das Projekt nicht sehen.",
            ));
        }
    }
    Ok(wanted.people.clone())
}

pub fn set(project: i64, wanted: &LevelInput) -> Result<()> {
    let people = Json(checked(project, wanted)?);
    let name = input::name(&wanted.name, 60)?;
    if wanted.standard {
        for mut level in of_projects(&[project])? {
            if level.standard && wanted.id != Some(level.id.get()) {
                level.standard = false;
                level.update()?;
            }
        }
    }
    let result = match wanted.id {
        Some(id) => {
            let mut level = level_of(project, id)?;
            level.name = name;
            level.least = wanted.least;
            level.people = people;
            level.standard = wanted.standard;
            level.update()
        }
        None => SecurityLevel::insert(NewSecurityLevel {
            project_id: project,
            name,
            least: wanted.least,
            people,
            standard: wanted.standard,
        }),
    };
    fail::named(
        result,
        "This name already exists.",
        "Diesen Namen gibt es schon.",
    )
    .map(drop)
}

pub fn remove(project: i64, id: i64) -> Result<()> {
    let level = level_of(project, id)?;
    if Issue::query().filter(Issue::SECURITY_ID.eq(id)).count()? > 0 {
        return Err(fail::invalid(
            "Issues still use this security level.",
            "Es gibt noch Vorgänge mit dieser Sicherheitsstufe.",
        ));
    }
    SecurityLevel::delete(level.id)
}

pub fn views(project: i64, for_admin: bool) -> Result<Vec<config::SecurityView>> {
    let found = of_projects(&[project])?;
    let ids = found.iter().flat_map(|level| level.people.0.clone());
    let names = crate::names::Names::load(ids.filter(|_| for_admin))?;
    let person = |id: &String| crate::project::members::Person {
        name: names.get(id).unwrap_or_default(),
        id: id.clone(),
    };
    Ok(found
        .into_iter()
        .map(|level| config::SecurityView {
            id: level.id.get(),
            name: level.name,
            standard: level.standard,
            least: level.least.filter(|_| for_admin),
            people: match for_admin {
                true => level.people.iter().map(person).collect(),
                false => Vec::new(),
            },
        })
        .collect())
}
