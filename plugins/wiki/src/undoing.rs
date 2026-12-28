use acloud::ErrorKind;
use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::moves::{self, MoveInput};
use crate::several::SeveralInput;
use crate::tables::WikiPage;
use crate::{removal, social};

#[data]
pub struct Back {
    pub action: String,
    #[serde(default)]
    pub to: Option<MoveInput>,
    pub steps: Vec<Step>,
}

#[data]
pub struct Step {
    pub page: Id,
    #[serde(default)]
    pub from: Option<MoveInput>,
    #[serde(default)]
    pub since: Option<Timestamp>,
    #[serde(default)]
    pub labels: Vec<String>,
}

fn seen(access: &Access, page: Id) -> Result<bool> {
    match access.page(page, Role::View) {
        Ok(_) => Ok(true),
        Err(error) if [ErrorKind::NotFound, ErrorKind::Denied].contains(&error.kind()) => Ok(false),
        Err(error) => Err(error),
    }
}

pub fn place(access: &Access, id: Id) -> Result<Option<MoveInput>> {
    let page = access.page(id, Role::Edit)?.page;
    if let Some(parent) = page.parent
        && !seen(access, parent)?
    {
        return Ok(None);
    }
    let next: Option<(Id,)> = statement(
        "SELECT id FROM wiki_page WHERE space = $1 AND parent IS NOT DISTINCT FROM $2 AND NOT is_post
           AND (position, id) > ($3, $4) ORDER BY position, id LIMIT 1",
    )
    .bind(page.space)
    .bind(page.parent)
    .bind(page.position)
    .bind(id)
    .one()?;
    let before = match next {
        Some((next,)) if seen(access, next)? => Some(next),
        _ => None,
    };
    Ok(Some(MoveInput {
        space: page.space,
        parent: page.parent,
        before,
    }))
}

fn changed_since() -> Error {
    refuse(
        "Someone changed this page in the meantime",
        "Jemand hat diese Seite inzwischen geändert",
    )
}

fn labels(access: &Access, step: &Step, was_added: bool) -> Result<()> {
    let mut held = social::labels_of(step.page)?;
    held.retain(|one| !step.labels.contains(one));
    if !was_added {
        held.extend_from_slice(&step.labels);
    }
    social::set_labels(access, step.page, &held)
}

fn moved(access: &Access, step: &Step, to: Option<&MoveInput>) -> Result<()> {
    let (Some(from), Some(to)) = (&step.from, to) else {
        return Err(Error::not_found());
    };
    let page = access.editable(step.page)?.page;
    if page.space != to.space || page.parent != to.parent {
        return Err(changed_since());
    }
    moves::move_page(access, step.page, from)
}

fn removed(access: &Access, step: &Step, state: &str) -> Result<()> {
    let page = access.page(step.page, Role::Edit)?.page;
    if page.state != state || page.state_at != step.since {
        return Err(changed_since());
    }
    removal::set_state(access, step.page, "current")
}

pub fn step(access: &Access, page: Id, input: &SeveralInput) -> Result<Option<Step>> {
    let mut step = Step {
        page,
        from: None,
        since: None,
        labels: Vec::new(),
    };
    match input.action.as_str() {
        "move" => {
            step.from = place(access, page)?;
            input.apply(access, page)?;
            Ok(step.from.is_some().then_some(step))
        }
        "label" | "unlabel" => {
            let before = social::labels_of(page)?;
            input.apply(access, page)?;
            let after = social::labels_of(page)?;
            let (more, less) = match input.action.as_str() {
                "label" => (after, before),
                _ => (before, after),
            };
            step.labels = more.into_iter().filter(|one| !less.contains(one)).collect();
            Ok(Some(step))
        }
        _ => {
            input.apply(access, page)?;
            step.since = WikiPage::get(page)?.state_at;
            Ok(Some(step))
        }
    }
}

pub fn take_back(access: &Access, back: &Back) -> Result<()> {
    crate::several::require_few(back.steps.len())?;
    for step in back.steps.iter().rev() {
        let done = match back.action.as_str() {
            "label" | "unlabel" => labels(access, step, back.action == "label"),
            "move" => moved(access, step, back.to.as_ref()),
            state @ ("archived" | "trashed") => removed(access, step, state),
            _ => Err(Error::not_found()),
        };
        done.map_err(|error| crate::several::named(access, step.page, error))?;
    }
    Ok(())
}
