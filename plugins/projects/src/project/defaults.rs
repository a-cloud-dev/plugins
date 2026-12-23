use acloud::prelude::*;

use crate::project::boards;
use crate::tables::{BoardColumn, ColumnStatus, IssueType, Project, Status, Transition};
use crate::tables::{NewBoardColumn, NewColumnStatus, NewIssueType, NewStatus, NewTransition};

const TYPES: [(&str, &str, &str, i32); 5] = [
    ("Epic", "bolt", "#9334e6", 0),
    ("Story", "bookmark", "#188038", 1),
    ("Task", "task_alt", "#1a73e8", 1),
    ("Bug", "bug_report", "#d93025", 1),
    ("Subtask", "subdirectory_arrow_right", "#5f6368", 2),
];

const STATUSES: [(&str, &str); 4] = [
    ("To Do", "todo"),
    ("In Progress", "progress"),
    ("In Review", "progress"),
    ("Done", "done"),
];

fn types(project: i64) -> Result<()> {
    for (position, (name, icon, color, level)) in (0..).zip(TYPES) {
        IssueType::insert(NewIssueType {
            project_id: project,
            name: name.to_owned(),
            icon: icon.to_owned(),
            color: color.to_owned(),
            level,
            position,
            layout: None,
        })?;
    }
    Ok(())
}

pub fn seed(project: &Project) -> Result<()> {
    let id = project.id.get();
    types(id)?;
    let board = boards::create(project)?;
    for (position, (name, category)) in (0..).zip(STATUSES) {
        let column = BoardColumn::insert(NewBoardColumn {
            board_id: board.id.get(),
            name: name.to_owned(),
            position,
            wip_limit: None,
        })?;
        let status = Status::insert(NewStatus {
            project_id: id,
            name: name.to_owned(),
            category: category.to_owned(),
            position,
        })?;
        ColumnStatus::insert(NewColumnStatus {
            column_id: column.id.get(),
            status_id: status.id.get(),
        })?;
        Transition::insert(NewTransition {
            project_id: id,
            name: name.to_owned(),
            from_status_id: None,
            to_status_id: status.id.get(),
            gate: None,
        })?;
    }
    Ok(())
}
