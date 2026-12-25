use acloud::http::Json;
use acloud::prelude::*;

use super::templates::{Template, Words};
use crate::fail::{self, Tongue};
use crate::issue::create::{self, Draft};
use crate::project::{boards, layout::Layout};
use crate::tables::{BoardColumn, ColumnStatus, IssueType, Project, Status, Transition};
use crate::tables::{NewBoardColumn, NewColumnStatus, NewIssueType, NewStatus, NewTransition};
use crate::transfer::paragraphs;

fn described(tongue: Tongue, questions: Option<Words>) -> Option<Json<Layout>> {
    let template = paragraphs(&tongue.say(questions?))?;
    Some(Json(Layout {
        template: Some(template),
        ..Layout::default()
    }))
}

fn types(project: i64, tongue: Tongue, template: &Template) -> Result<()> {
    let main = template.types.iter().position(|seed| seed.level == 1);
    for (at, seed) in template.types.iter().enumerate() {
        let questions = template.questions.filter(|_| Some(at) == main);
        IssueType::insert(NewIssueType {
            project_id: project,
            name: tongue.say(seed.name),
            icon: seed.icon.to_owned(),
            color: seed.color.to_owned(),
            level: seed.level,
            position: at as i32,
            layout: described(tongue, questions),
            origin_id: None,
        })?;
    }
    Ok(())
}

pub fn seed(project: &Project, tongue: Tongue, template: &Template) -> Result<()> {
    let id = project.id.get();
    types(id, tongue, template)?;
    let board = boards::create(project)?;
    for (position, (words, category)) in (0..).zip(template.statuses) {
        let name = tongue.say(*words);
        let column = BoardColumn::insert(NewBoardColumn {
            board_id: board.id.get(),
            name: name.clone(),
            position,
            wip_limit: None,
        })?;
        let status = Status::insert(NewStatus {
            project_id: id,
            name: name.clone(),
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
            name,
            from_status_id: None,
            to_status_id: status.id.get(),
            gate: None,
        })?;
    }
    Ok(())
}

pub fn examples(project: i64, tongue: Tongue, template: &Template) -> Result<()> {
    let kinds = super::config::types(project)?;
    let main = kinds.iter().find(|kind| kind.level == 1);
    let main = main.ok_or_else(fail::not_found)?.id.get();
    let statuses = super::config::statuses(project)?;
    for (words, at, kind) in template.examples {
        let draft = Draft {
            type_id: kinds.get(*kind).map_or(main, |kind| kind.id.get()),
            summary: tongue.say(*words),
            status_id: statuses.get(*at).map(|status| status.id.get()),
            labels: vec![tongue.say(("example", "beispiel"))],
            ..Draft::default()
        };
        create::create(project, &draft)?;
    }
    Ok(())
}
