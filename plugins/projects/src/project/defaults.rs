use acloud::http::Json;
use acloud::prelude::*;

use crate::fail;
use crate::project::{boards, layout::Layout};
use crate::tables::{BoardColumn, ColumnStatus, IssueType, Project, Status, Transition};
use crate::tables::{NewBoardColumn, NewColumnStatus, NewIssueType, NewStatus, NewTransition};
use crate::transfer::import::paragraphs;

type TypeSeed = (&'static str, &'static str, &'static str, i32);

struct Template {
    types: &'static [TypeSeed],
    statuses: &'static [(&'static str, &'static str)],
}

const EPIC: TypeSeed = ("Epic", "bolt", "#9334e6", 0);
const STORY: TypeSeed = ("Story", "bookmark", "#188038", 1);
const TASK: TypeSeed = ("Task", "task_alt", "#1a73e8", 1);
const BUG: TypeSeed = ("Bug", "bug_report", "#d93025", 1);
const SUBTASK: TypeSeed = ("Subtask", "subdirectory_arrow_right", "#5f6368", 2);

const SOFTWARE: Template = Template {
    types: &[EPIC, STORY, TASK, BUG, SUBTASK],
    statuses: &[
        ("To Do", "todo"),
        ("In Progress", "progress"),
        ("In Review", "progress"),
        ("Done", "done"),
    ],
};

const BUGS: Template = Template {
    types: &[BUG, TASK, SUBTASK],
    statuses: &[
        ("Reported", "todo"),
        ("Confirmed", "todo"),
        ("In Progress", "progress"),
        ("In Test", "progress"),
        ("Done", "done"),
    ],
};

const TASKS: Template = Template {
    types: &[TASK, SUBTASK],
    statuses: &[
        ("To Do", "todo"),
        ("In Progress", "progress"),
        ("Done", "done"),
    ],
};

pub const NAMES: [&str; 4] = ["scrum", "kanban", "bugs", "tasks"];

pub fn has_examples(template: &str) -> bool {
    matches!(template, "scrum" | "kanban")
}

fn described() -> Option<Json<Layout>> {
    let text = fail::pick(
        "What I did:\n\nWhat happened:\n\nWhat should have happened:",
        "Was ich getan habe:\n\nWas passiert ist:\n\nWas hätte passieren sollen:",
    );
    paragraphs(&text).map(|template| {
        Json(Layout {
            template: Some(template),
            ..Layout::default()
        })
    })
}

fn types(project: i64, seeds: &[TypeSeed], is_tracker: bool) -> Result<()> {
    for (position, (name, icon, color, level)) in (0..).zip(seeds) {
        IssueType::insert(NewIssueType {
            project_id: project,
            name: (*name).to_owned(),
            icon: (*icon).to_owned(),
            color: (*color).to_owned(),
            level: *level,
            position,
            layout: if is_tracker && *name == BUG.0 {
                described()
            } else {
                None
            },
            origin_id: None,
        })?;
    }
    Ok(())
}

pub fn seed(project: &Project, template: &str) -> Result<()> {
    let id = project.id.get();
    let is_tracker = template == "bugs";
    let template = match template {
        "bugs" => BUGS,
        "tasks" => TASKS,
        _ => SOFTWARE,
    };
    types(id, template.types, is_tracker)?;
    let board = boards::create(project)?;
    for (position, (name, category)) in (0..).zip(template.statuses) {
        let column = BoardColumn::insert(NewBoardColumn {
            board_id: board.id.get(),
            name: (*name).to_owned(),
            position,
            wip_limit: None,
        })?;
        let status = Status::insert(NewStatus {
            project_id: id,
            name: (*name).to_owned(),
            category: (*category).to_owned(),
            position,
            origin_id: None,
        })?;
        ColumnStatus::insert(NewColumnStatus {
            column_id: column.id.get(),
            status_id: status.id.get(),
        })?;
        Transition::insert(NewTransition {
            project_id: id,
            type_id: None,
            name: (*name).to_owned(),
            from_status_id: None,
            to_status_id: status.id.get(),
            gate: None,
        })?;
    }
    Ok(())
}
