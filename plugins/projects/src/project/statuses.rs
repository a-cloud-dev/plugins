use acloud::prelude::*;

use super::{change, drawing};
use crate::issue::restatus;
use crate::tables::{NewStatus, Status};
use crate::{fail, input, rules};

pub fn one(project: i64, id: i64) -> Result<Status> {
    let found = Status::find(Id::from(id))?.filter(|s| s.project_id == project);
    found.ok_or_else(|| fail::invalid("Unknown status.", "Unbekannter Status."))
}

fn follower(status: i64, project: i64) -> Result<Option<Status>> {
    Status::query()
        .filter(Status::ORIGIN_ID.eq(status))
        .filter(Status::PROJECT_ID.eq(project))
        .first()
}

fn hand_over(from: &Status, to: &Status) -> Result<()> {
    restatus::all(from, to)?;
    rules::restatus(from, to)
}

fn empty(from: &Status, to: &Status) -> Result<()> {
    if from.id == to.id {
        return Err(fail::invalid(
            "Choose another status for the issues.",
            "Bitte einen anderen Status für die Vorgänge wählen.",
        ));
    }
    hand_over(from, to)?;
    let theirs = Status::query()
        .filter(Status::ORIGIN_ID.eq(from.id.get()))
        .all()?;
    for own in theirs {
        if let Some(heir) = follower(to.id.get(), own.project_id)? {
            hand_over(&own, &heir)?;
        }
    }
    Ok(())
}

pub fn delete(project: i64, id: i64, heir: Option<i64>) -> Result<()> {
    let status = one(project, id)?;
    if let Some(heir) = heir {
        empty(&status, &one(project, heir)?)?;
    }
    if change::is_used(project, "status", id)? {
        return Err(fail::invalid(
            "Issues still use this status.",
            "Es gibt noch Vorgänge mit diesem Status.",
        ));
    }
    let count = Status::query()
        .filter(Status::PROJECT_ID.eq(project))
        .count()?;
    if count <= 1 {
        return Err(fail::invalid(
            "A project needs a status.",
            "Ein Projekt braucht einen Status.",
        ));
    }
    Status::delete(status.id)
}

pub fn add(project: i64, name: &str, kind: &str, at: Option<(f64, f64)>) -> Result<()> {
    let position = Status::query()
        .filter(Status::PROJECT_ID.eq(project))
        .count()?;
    let made = change::taken(Status::insert(NewStatus {
        project_id: project,
        name: input::name(name, 60)?,
        category: change::category(kind)?,
        position: i32::try_from(position).unwrap_or(i32::MAX),
        origin_id: None,
    }))?;
    at.map_or(Ok(()), |at| {
        drawing::place(project, Some(made.id.get()), at)
    })
}
