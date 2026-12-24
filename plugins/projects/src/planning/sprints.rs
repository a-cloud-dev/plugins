use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::{fields, history};
use crate::project::boards;
use crate::project::rights::{self, Right};
use crate::tables::{Issue, NewSprint, Project, Sprint};
use crate::{dates, fail, input, rules, signals};

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct SprintView {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub goal: String,
    pub state: String,
    pub starts_at: Option<i64>,
    pub ends_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub committed_points: Option<f64>,
    pub completed_points: Option<f64>,
    pub capacity: Option<f64>,
}

impl From<Sprint> for SprintView {
    fn from(s: Sprint) -> Self {
        Self {
            id: s.id.get(),
            project_id: s.project_id,
            name: s.name,
            goal: s.goal,
            state: s.state,
            starts_at: s.starts_at,
            ends_at: s.ends_at,
            completed_at: s.completed_at,
            committed_points: s.committed_points,
            completed_points: s.completed_points,
            capacity: s.capacity,
        }
    }
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct SprintStart {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub goal: String,
    pub starts_at: i64,
    pub ends_at: i64,
}

fn load(id: i64, need: Level) -> Result<Sprint> {
    let sprint = Sprint::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    access::require(sprint.project_id, need)?;
    Ok(sprint)
}

pub fn managed(id: i64) -> Result<Sprint> {
    let sprint = load(id, Level::Viewer)?;
    rights::require(&Project::get(Id::from(sprint.project_id))?, Right::Sprints)?;
    Ok(sprint)
}

fn changed(project: i64) -> Result<()> {
    signals::members_changed(project)
}

pub fn create(project: i64, name: Option<&str>) -> Result<SprintView> {
    let (found, _) = access::project(project, Level::Member)?;
    let count = Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .count()?;
    let name = match name {
        Some(name) if !name.trim().is_empty() => input::name(name, 80)?,
        _ => format!("{} Sprint {}", found.key, count + 1),
    };
    let sprint = Sprint::insert(NewSprint {
        project_id: project,
        board_id: boards::main(project)?.id.get(),
        name,
        goal: String::new(),
        state: "planned".to_owned(),
        starts_at: None,
        ends_at: None,
        completed_at: None,
        committed_points: None,
        completed_points: None,
        capacity: None,
        created_at: dates::now(),
    })?;
    announced(&sprint, "sprintCreated")?;
    changed(project)?;
    Ok(sprint.into())
}

#[derive(Default)]
pub struct Past {
    pub name: String,
    pub closed_at: Option<i64>,
    pub committed: f64,
    pub completed: f64,
}

pub fn recall(project: i64, past: Vec<Past>) -> Result<()> {
    access::project(project, Level::Admin)?;
    let board = boards::main(project)?.id.get();
    let now = dates::now();
    let made = past.into_iter().map(|one| NewSprint {
        project_id: project,
        board_id: board,
        name: one.name,
        goal: String::new(),
        state: one.closed_at.map_or("planned", |_| "closed").to_owned(),
        starts_at: None,
        ends_at: one.closed_at,
        completed_at: one.closed_at,
        committed_points: one.closed_at.map(|_| one.committed),
        completed_points: one.closed_at.map(|_| one.completed),
        capacity: None,
        created_at: now,
    });
    Sprint::insert_all(made)?;
    changed(project)
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub starts_at: i64,
    pub ends_at: i64,
}

#[acloud::data]
pub struct Renaming {
    pub name: String,
    #[serde(default)]
    pub goal: String,
    #[serde(default)]
    pub capacity: Option<f64>,
    #[serde(default, deserialize_with = "input::nullable")]
    pub span: Option<Option<Span>>,
}

const RENAMED: &str = r#"UPDATE "activity" SET
    "old_value" = CASE WHEN "old_value" = $2 THEN $3 ELSE "old_value" END,
    "new_value" = CASE WHEN "new_value" = $2 THEN $3 ELSE "new_value" END
  WHERE "field" = 'sprint' AND ("old_value" = $2 OR "new_value" = $2)
    AND "issue_id" IN (SELECT "id" FROM "issue" WHERE "project_id" = $1)"#;

fn call(sprint: &mut Sprint, name: String) -> Result<()> {
    if sprint.name == name {
        return Ok(());
    }
    let old = std::mem::replace(&mut sprint.name, name.clone());
    acloud::db::statement(RENAMED)
        .bind(sprint.project_id)
        .bind(old)
        .bind(name)
        .execute()?;
    Ok(())
}

fn announced(sprint: &Sprint, event: &str) -> Result<()> {
    let told = [
        ("sprint", sprint.name.as_str()),
        ("goal", sprint.goal.as_str()),
    ];
    rules::alone::announce(sprint.project_id, event, &told)
}

fn tell_rules(sprint: &Sprint, event: &str) -> Result<()> {
    announced(sprint, event)?;
    let id = sprint.id.get();
    let held = || {
        Issue::query()
            .filter(Issue::SPRINT_ID.eq(id))
            .filter(Issue::ARCHIVED_AT.is_null())
            .all()
    };
    rules::queue_many(sprint.project_id, event, held)
}

pub fn in_order(starts_at: i64, ends_at: i64) -> Result<()> {
    if ends_at > starts_at {
        return Ok(());
    }
    Err(fail::invalid(
        "The end must follow the start.",
        "Das Ende muss nach dem Beginn liegen.",
    ))
}

fn plan(sprint: &mut Sprint, span: Option<&Span>) -> Result<()> {
    let wanted = (span.map(|s| s.starts_at), span.map(|s| s.ends_at));
    if wanted == (sprint.starts_at, sprint.ends_at) {
        return Ok(());
    }
    managed(sprint.id.get())?;
    if sprint.state == "closed" || (span.is_none() && sprint.state == "active") {
        return Err(fail::invalid(
            "A running sprint needs its dates, and those of a closed one stay.",
            "Ein laufender Sprint braucht seine Daten, die eines abgeschlossenen bleiben.",
        ));
    }
    if let Some(span) = span {
        in_order(span.starts_at, span.ends_at)?;
    }
    (sprint.starts_at, sprint.ends_at) = wanted;
    Ok(())
}

pub fn rename(id: i64, wanted: &Renaming) -> Result<SprintView> {
    let mut sprint = load(id, Level::Member)?;
    let (name, goal) = (&wanted.name, &wanted.goal);
    sprint.capacity = wanted.capacity.map(fields::points).transpose()?;
    call(&mut sprint, input::name(name, 80)?)?;
    sprint.goal = input::short(goal, 500)?;
    if let Some(span) = &wanted.span {
        plan(&mut sprint, span.as_ref())?;
    }
    sprint.update()?;
    changed(sprint.project_id)?;
    Ok(sprint.into())
}

fn points(sprint: i64, resolved_only: bool) -> Result<f64> {
    let query = Issue::query()
        .filter(Issue::SPRINT_ID.eq(sprint))
        .filter(Issue::ARCHIVED_AT.is_null());
    let found = if resolved_only {
        query.filter(Issue::RESOLVED_AT.is_not_null()).all()?
    } else {
        query.all()?
    };
    Ok(found.iter().filter_map(|i| i.points).sum())
}

pub fn start(id: i64, input: &SprintStart) -> Result<SprintView> {
    let mut sprint = managed(id)?;
    if sprint.state != "planned" {
        return Err(fail::invalid(
            "Only a planned sprint can be started.",
            "Nur ein geplanter Sprint kann gestartet werden.",
        ));
    }
    in_order(input.starts_at, input.ends_at)?;
    if Issue::query()
        .filter(Issue::SPRINT_ID.eq(id))
        .filter(Issue::ARCHIVED_AT.is_null())
        .count()?
        == 0
    {
        return Err(fail::invalid(
            "Put issues into the sprint before you start it.",
            "Bitte zuerst Vorgänge in den Sprint legen.",
        ));
    }
    if let Some(name) = input.name.as_deref().filter(|n| !n.trim().is_empty()) {
        call(&mut sprint, input::name(name, 80)?)?;
    }
    sprint.goal = input::short(&input.goal, 500)?;
    sprint.state = "active".to_owned();
    sprint.starts_at = Some(input.starts_at);
    sprint.ends_at = Some(input.ends_at);
    sprint.committed_points = Some(points(id, false)?);
    sprint.update()?;
    tell_rules(&sprint, "sprintStarted")?;
    changed(sprint.project_id)?;
    Ok(sprint.into())
}

fn finished(project: i64, sprint: i64) -> Result<()> {
    let ids = acloud::db::statement(HALF_DONE).bind(sprint);
    let ids = super::ids(ids)?;
    if ids.is_empty() {
        return Ok(());
    }
    let held = Issue::query()
        .filter(Issue::ID.is_in(ids.into_iter().map(Id::from)))
        .order_by("number")
        .all()?;
    let key = Project::get(Id::from(project))?.key;
    let all = held.len();
    let known: Vec<String> = crate::secrecy::visible(held)?
        .iter()
        .take(5)
        .map(|issue| format!("{key}-{}", issue.number))
        .collect();
    let named = match known.is_empty() {
        true => all.to_string(),
        false => known.join(", "),
    };
    Err(fail::invalid(
        &format!(
            "Finished, but with open subtasks: {named}. Finish the subtasks or open the issue again."
        ),
        &format!(
            "Erledigt, aber mit offenen Unteraufgaben: {named}. Bitte die Unteraufgaben erledigen oder den Vorgang wieder öffnen."
        ),
    ))
}

fn move_open(sprint: i64, to: Option<i64>) -> Result<()> {
    let name = |id: i64| Sprint::get(Id::from(id)).map(|sprint| sprint.name);
    let (old, new) = (name(sprint)?, to.map(name).transpose()?);
    let open = Issue::query()
        .filter(Issue::SPRINT_ID.eq(sprint))
        .filter(Issue::RESOLVED_AT.is_null())
        .filter(Issue::ARCHIVED_AT.is_null())
        .all()?;
    for mut issue in open {
        issue.sprint_id = to;
        issue.updated_at = dates::now();
        history::activity(issue.id.get(), "sprint", Some(old.clone()), new.clone())?;
        issue.update()?;
    }
    Ok(())
}

const HALF_DONE: &str = r#"SELECT i."id" FROM "issue" i
    WHERE i."sprint_id" = $1 AND i."resolved_at" IS NOT NULL AND i."archived_at" IS NULL
      AND EXISTS (SELECT 1 FROM "issue" k JOIN "issue_type" t ON t."id" = k."type_id"
        WHERE k."parent_id" = i."id" AND t."level" > 1 AND k."resolved_at" IS NULL AND k."archived_at" IS NULL)
    LIMIT 100"#;

pub fn complete(id: i64, move_to: Option<i64>) -> Result<SprintView> {
    let mut sprint = managed(id)?;
    if sprint.state != "active" {
        return Err(fail::invalid(
            "Only the active sprint can be completed.",
            "Nur der laufende Sprint kann abgeschlossen werden.",
        ));
    }
    if let Some(target) = move_to {
        let target = Sprint::find(Id::from(target))?
            .filter(|s| s.project_id == sprint.project_id && s.state != "closed");
        if target.is_none_or(|s| s.id.get() == id) {
            return Err(fail::invalid(
                "Choose another sprint.",
                "Bitte einen anderen Sprint wählen.",
            ));
        }
    }
    finished(sprint.project_id, id)?;
    sprint.completed_points = Some(points(id, true)?);
    sprint.completed_at = Some(dates::now());
    sprint.state = "closed".to_owned();
    tell_rules(&sprint, "sprintCompleted")?;
    move_open(id, move_to)?;
    sprint.update()?;
    changed(sprint.project_id)?;
    Ok(sprint.into())
}

pub fn remove(id: i64) -> Result<()> {
    let sprint = managed(id)?;
    if sprint.state == "active" {
        return Err(fail::invalid(
            "Complete the active sprint first.",
            "Bitte zuerst den laufenden Sprint abschließen.",
        ));
    }
    let project = sprint.project_id;
    acloud::db::statement(r#"UPDATE "issue" SET "sprint_id" = NULL WHERE "sprint_id" = $1"#)
        .bind(id)
        .execute()?;
    Sprint::delete(sprint.id)?;
    changed(project)
}
