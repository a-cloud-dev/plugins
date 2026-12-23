use acloud::prelude::*;

use crate::planning::reopen;
use crate::planning::sprints::{self, Renaming, SprintStart};
use crate::screens::bodies::SprintOp;

pub fn sprint(project: i64, op: SprintOp) -> Result<()> {
    match op {
        SprintOp::Create => sprints::create(project, None).map(drop),
        SprintOp::Rename {
            id,
            name,
            goal,
            capacity,
            span,
        } => {
            let wanted = Renaming {
                name,
                goal,
                capacity,
                span,
            };
            sprints::rename(id, &wanted).map(drop)
        }
        SprintOp::Remove { id } => sprints::remove(id),
        SprintOp::Start {
            id,
            name,
            goal,
            starts_at,
            ends_at,
        } => {
            let start = SprintStart {
                name: Some(name),
                goal,
                starts_at,
                ends_at,
            };
            sprints::start(id, &start).map(drop)
        }
        SprintOp::Complete {
            id,
            move_to,
            into_new,
        } => {
            let made = into_new.then(|| sprints::create(project, None));
            let made = made.transpose()?.map(|sprint| sprint.id);
            sprints::complete(id, made.or(move_to)).map(drop)
        }
        SprintOp::Reopen { id, ends_at } => reopen::run(id, ends_at).map(drop),
    }
}
