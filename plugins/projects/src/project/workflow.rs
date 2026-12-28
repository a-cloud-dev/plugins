use acloud::prelude::*;

use super::config::{self, TransitionView};
use crate::issue::create::start_status;
use crate::tables::{Issue, IssueType, NewTransition, Transition};
use crate::{fail, input};

pub fn of(project: i64, kind: i64) -> Result<Vec<TransitionView>> {
    let all = config::transitions(project)?;
    let (own, shared): (Vec<_>, Vec<_>) = all.into_iter().partition(|t| t.type_id.is_some());
    let own: Vec<_> = own
        .into_iter()
        .filter(|t| t.type_id == Some(kind))
        .collect();
    Ok(if own.is_empty() { shared } else { own })
}

fn holds(ways: &[TransitionView], status: i64) -> bool {
    ways.iter()
        .any(|t| t.to_status_id == status || t.from_status_id == Some(status))
}

pub fn has_status(project: i64, kind: i64, status: i64) -> Result<bool> {
    let ways = of(project, kind)?;
    let is_own = ways.iter().any(|t| t.type_id.is_some());
    Ok(!is_own || holds(&ways, status))
}

pub fn next(project: i64, kind: i64, status: i64) -> Result<Vec<TransitionView>> {
    let ways = of(project, kind)?;
    let is_own = ways.iter().any(|t| t.type_id.is_some());
    let is_stray = is_own && !holds(&ways, status);
    let mut open: Vec<_> = ways
        .into_iter()
        .filter(|t| is_stray || t.from_status_id.is_none_or(|from| from == status))
        .filter(|t| t.to_status_id != status)
        .collect();
    open.sort_by_key(|t| (t.to_status_id, t.from_status_id.is_none()));
    open.dedup_by_key(|t| t.to_status_id);
    Ok(open)
}

fn not_allowed() -> acloud::Error {
    fail::invalid(
        "This transition is not allowed.",
        "Dieser Übergang ist nicht erlaubt.",
    )
}

pub fn way(issue: &Issue, to: i64) -> Result<TransitionView> {
    let open = next(issue.project_id, issue.type_id, issue.status_id)?;
    open.into_iter()
        .find(|t| t.to_status_id == to)
        .ok_or_else(not_allowed)
}

pub fn enter(issue: &Issue) -> Result<()> {
    let (project, status) = (issue.project_id, issue.status_id);
    if start_status(project, Some(issue.type_id), None)?.id.get() == status {
        return Ok(());
    }
    if !has_status(project, issue.type_id, status)? {
        return Err(not_allowed());
    }
    let mut refused = None;
    for way in of(project, issue.type_id)? {
        if way.to_status_id != status {
            continue;
        }
        match way.gate.map_or(Ok(()), |gate| gate.lets_in(issue)) {
            Ok(()) => return Ok(()),
            Err(error) => refused = refused.or(Some(error)),
        }
    }
    refused.map_or(Ok(()), Err)
}

fn kind_of(project: i64, id: i64) -> Result<IssueType> {
    let found = IssueType::find(Id::from(id))?.filter(|kind| kind.project_id == project);
    found.ok_or_else(fail::not_found)
}

fn own(project: i64, kind: i64) -> Result<Vec<Transition>> {
    Transition::query()
        .filter(Transition::PROJECT_ID.eq(project))
        .filter(Transition::TYPE_ID.eq(kind))
        .all()
}

pub struct Step {
    pub name: String,
    pub kind: Option<i64>,
    pub from: Option<i64>,
    pub to: i64,
}

pub fn add(project: i64, step: &Step) -> Result<()> {
    for status in step.from.into_iter().chain([step.to]) {
        super::statuses::one(project, status)?;
    }
    if let Some(kind) = step.kind {
        kind_of(project, kind)?;
        if own(project, kind)?.is_empty() {
            return Err(fail::invalid(
                "Give this type its own workflow first.",
                "Bitte diesem Typ zuerst einen eigenen Ablauf geben.",
            ));
        }
    }
    let made = Transition::insert(NewTransition {
        project_id: project,
        type_id: step.kind,
        name: input::name(&step.name, 60)?,
        from_status_id: step.from,
        to_status_id: step.to,
        gate: None,
    });
    fail::named(
        made,
        "This name already exists.",
        "Diesen Namen gibt es schon.",
    )
    .map(drop)
}

pub fn remove(project: i64, id: i64) -> Result<()> {
    let found = Transition::find(Id::from(id))?.filter(|t| t.project_id == project);
    let step = found.ok_or_else(fail::not_found)?;
    let is_last = match step.type_id {
        Some(kind) => own(project, kind)?.len() == 1,
        None => false,
    };
    if is_last {
        return Err(fail::invalid(
            "A workflow needs a step. Use the shared workflow instead.",
            "Ein Ablauf braucht einen Schritt. Nimm stattdessen den gemeinsamen Ablauf.",
        ));
    }
    Transition::delete(step.id)
}

pub fn separate(project: i64, kind: i64, is_own: bool) -> Result<()> {
    kind_of(project, kind)?;
    let held = own(project, kind)?;
    if !is_own {
        return held
            .into_iter()
            .try_for_each(|step| Transition::delete(step.id));
    }
    if !held.is_empty() {
        return Ok(());
    }
    let shared = Transition::query()
        .filter(Transition::PROJECT_ID.eq(project))
        .filter(Transition::TYPE_ID.is_null())
        .order_by("id")
        .all()?;
    for step in shared {
        Transition::insert(NewTransition {
            project_id: project,
            type_id: Some(kind),
            name: step.name,
            from_status_id: step.from_status_id,
            to_status_id: step.to_status_id,
            gate: step.gate,
        })?;
    }
    Ok(())
}
