use acloud::prelude::*;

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
        SprintOp::Complete { id, move_to } => sprints::complete(id, move_to).map(drop),
    }
}
