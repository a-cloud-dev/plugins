use acloud::http::Json;
use acloud::prelude::*;

use super::{boards, shape};
use crate::access::{self, Level};
use crate::fail;
use crate::tables::{BoardColumn, ColumnStatus, CustomField, IssueType, NewBoardColumn};
use crate::tables::{NewColumnStatus, NewTransition, Project, Status, Transition};
use parts::{Pairs, same, translated};

pub mod parts;

const MOST: usize = 20;

#[acloud::data]
#[derive(Clone, Default)]
pub struct Shared {
    pub from: Option<String>,
    pub key: Option<String>,
    pub with: Vec<String>,
    pub hidden: usize,
}

fn followers(project: i64) -> Result<Vec<Project>> {
    Project::query()
        .filter(Project::FOLLOWS_ID.eq(project))
        .order_by("id")
        .all()
}

pub fn view(project: &Project) -> Result<Shared> {
    let mut shared = Shared::default();
    if let Some(from) = project.follows_id {
        shared.from = Some(String::new());
        if access::may(from, &access::person(), Level::Viewer)? {
            let source = Project::get(Id::from(from))?;
            shared.from = Some(source.name);
            shared.key = Some(source.key);
        }
    }
    for follower in followers(project.id.get())? {
        if access::may(follower.id.get(), &access::person(), Level::Viewer)? {
            shared.with.push(follower.name);
        } else {
            shared.hidden += 1;
        }
    }
    Ok(shared)
}

pub fn own_settings(project: i64) -> Result<()> {
    if Project::get(Id::from(project))?.follows_id.is_none() {
        return Ok(());
    }
    Err(fail::invalid(
        "These settings come from another project. Change them there.",
        "Diese Einstellungen kommen aus einem anderen Projekt. Bitte dort ändern.",
    ))
}

fn fitting(project: &Project, source: &Project) -> Result<()> {
    let (own, theirs) = (project.id.get(), source.id.get());
    if own == theirs || source.follows_id.is_some() || !followers(own)?.is_empty() {
        return Err(fail::invalid(
            "Choose a project with its own settings, and none that already uses these.",
            "Bitte ein Projekt mit eigenen Einstellungen wählen, das nicht schon diese nutzt.",
        ));
    }
    if followers(theirs)?.len() >= MOST {
        return Err(fail::invalid(
            "At most 20 projects can use the same settings.",
            "Höchstens 20 Projekte können dieselben Einstellungen nutzen.",
        ));
    }
    Ok(())
}

pub fn follow(project: i64, source: Option<i64>) -> Result<()> {
    let (mut project, _) = access::project(project, Level::Admin)?;
    forget(project.id.get())?;
    if let Some(source) = source {
        let (source, _) = access::project(source, Level::Viewer)?;
        fitting(&project, &source)?;
    }
    project.follows_id = source;
    let project = project.update()?;
    match source {
        Some(source) => take_over(source, project.id.get()),
        None => Ok(()),
    }
}

pub fn begin(project: &Project, source: i64) -> Result<()> {
    let board = boards::main(project.id.get())?.id.get();
    let theirs = boards::columns(boards::main(source)?.id.get())?;
    follow(project.id.get(), Some(source))?;
    for (mut column, held) in boards::columns(board)? {
        let near = theirs
            .iter()
            .position(|(like, _)| same(&like.name, &column.name));
        match near {
            Some(at) => {
                column.position = i32::try_from(at).unwrap_or(i32::MAX);
                column.wip_limit = theirs[at].0.wip_limit;
                column.update()?;
            }
            None if held.is_empty() => BoardColumn::delete(column.id)?,
            None => {}
        }
    }
    Ok(())
}

pub fn release(source: i64) -> Result<()> {
    for mut follower in followers(source)? {
        let id = follower.id.get();
        follower.follows_id = None;
        follower.update()?;
        forget(id)?;
    }
    Ok(())
}

fn forget(project: i64) -> Result<()> {
    parts::forget::<IssueType>(project)?;
    parts::forget::<Status>(project)?;
    parts::forget::<CustomField>(project)
}

pub fn pass_on(source: i64) -> Result<()> {
    for follower in followers(source)? {
        take_over(source, follower.id.get())?;
        crate::signals::members_changed(follower.id.get())?;
    }
    Ok(())
}

fn take_over(source: i64, project: i64) -> Result<()> {
    let none = Pairs::new();
    let (fields, _) = parts::take::<CustomField>(source, project, &none)?;
    let (statuses, fresh) = parts::take::<Status>(source, project, &none)?;
    place(source, project, &fresh)?;
    let (kinds, _) = parts::take::<IssueType>(source, project, &fields)?;
    take_steps(source, project, &statuses, &kinds, &fields)
}

fn place(source: i64, project: i64, fresh: &[(i64, i64)]) -> Result<()> {
    if fresh.is_empty() {
        return Ok(());
    }
    let board = boards::main(project)?.id.get();
    let mut own = boards::columns(board)?;
    let theirs = boards::columns(boards::main(source)?.id.get())?;
    for (origin, status) in fresh {
        let Some((like, _)) = theirs.iter().find(|(_, held)| held.contains(origin)) else {
            continue;
        };
        let near = own.iter().position(|(own, _)| same(&own.name, &like.name));
        let at = match near {
            Some(at) => at,
            None => {
                let made = BoardColumn::insert(NewBoardColumn {
                    board_id: board,
                    name: like.name.clone(),
                    position: own.iter().map(|(c, _)| c.position + 1).max().unwrap_or(0),
                    wip_limit: None,
                })?;
                own.push((made, Vec::new()));
                own.len() - 1
            }
        };
        ColumnStatus::insert(NewColumnStatus {
            column_id: own[at].0.id.get(),
            status_id: *status,
        })?;
    }
    Ok(())
}

fn take_steps(
    source: i64,
    project: i64,
    statuses: &Pairs,
    kinds: &Pairs,
    fields: &Pairs,
) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "transition" WHERE "project_id" = $1"#)
        .bind(project)
        .execute()?;
    let steps = Transition::query()
        .filter(Transition::PROJECT_ID.eq(source))
        .order_by("id")
        .all()?;
    let own = |id: i64, pairs: &Pairs| pairs.get(&id).copied().ok_or_else(fail::not_found);
    for step in steps {
        Transition::insert(NewTransition {
            project_id: project,
            type_id: step.type_id.map(|id| own(id, kinds)).transpose()?,
            name: step.name,
            from_status_id: step
                .from_status_id
                .map(|id| own(id, statuses))
                .transpose()?,
            to_status_id: own(step.to_status_id, statuses)?,
            gate: step.gate.map(|Json(mut gate)| {
                gate.needs = translated(&gate.needs, fields);
                gate.shapes = shape::translated(gate.shapes, fields);
                gate.actions = crate::rules::translated(&gate.actions, kinds, fields);
                Json(gate)
            }),
        })?;
    }
    super::passing::settle(project)
}
