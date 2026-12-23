use acloud::http::Json;
use acloud::prelude::*;

use crate::access::{self, Level};
use crate::project::workflow::{self, Step};
use crate::project::{boards, directory, gate, layout, sharing};
use crate::tables::IssueVersion;
use crate::tables::{BoardColumn, Component, CustomField, FixVersion, Issue, IssueType};
use crate::tables::{ColumnStatus, NewColumnStatus};
use crate::tables::{NewBoardColumn, NewComponent, NewCustomField, NewFixVersion};
use crate::tables::{NewIssueType, NewStatus, Status};
use crate::{dates, fail, input, rules, secrecy, signals};
pub use types::{ColumnInput, ConfigChange};

mod types;

fn taken<T>(result: Result<T>) -> Result<T> {
    fail::named(
        result,
        "This name already exists.",
        "Diesen Namen gibt es schon.",
    )
}

fn category(text: &str) -> Result<String> {
    match text {
        "todo" | "progress" | "done" => Ok(text.to_owned()),
        _ => Err(fail::invalid(
            "Choose to do, in progress or done.",
            "Bitte Zu erledigen, In Arbeit oder Fertig wählen.",
        )),
    }
}

fn owned<T: Table>(found: Option<T>) -> Result<T> {
    found.ok_or_else(fail::not_found)
}

pub fn status_of(project: i64, id: i64) -> Result<Status> {
    let found = Status::find(Id::from(id))?.filter(|s| s.project_id == project);
    found.ok_or_else(|| fail::invalid("Unknown status.", "Unbekannter Status."))
}

fn version_of(project: i64, id: i64) -> Result<FixVersion> {
    owned(FixVersion::find(Id::from(id))?.filter(|v| v.project_id == project))
}

fn is_used(project: i64, column: &str, id: i64) -> Result<bool> {
    let query = Issue::query().filter(Issue::PROJECT_ID.eq(project));
    let found = match column {
        "status" => query.filter(Issue::STATUS_ID.eq(id)).count()?,
        _ => query.filter(Issue::TYPE_ID.eq(id)).count()?,
    };
    Ok(found > 0)
}

fn delete_status(project: i64, id: i64) -> Result<()> {
    let status = status_of(project, id)?;
    if is_used(project, "status", id)? {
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

fn delete_type(project: i64, id: i64) -> Result<()> {
    let kind = owned(IssueType::find(Id::from(id))?.filter(|t| t.project_id == project))?;
    if is_used(project, "type", id)? {
        return Err(fail::invalid(
            "Issues still use this type.",
            "Es gibt noch Vorgänge mit diesem Typ.",
        ));
    }
    IssueType::delete(kind.id)
}

fn add_status(project: i64, name: &str, kind: &str) -> Result<()> {
    let position = Status::query()
        .filter(Status::PROJECT_ID.eq(project))
        .count()?;
    taken(Status::insert(NewStatus {
        project_id: project,
        name: input::name(name, 60)?,
        category: category(kind)?,
        position: i32::try_from(position).unwrap_or(i32::MAX),
        origin_id: None,
    }))?;
    Ok(())
}

fn set_columns(project: i64, board: Option<i64>, columns: Vec<ColumnInput>) -> Result<()> {
    let statuses = crate::project::config::statuses(project)?;
    let main = boards::main(project)?.id.get();
    let board = boards::one(project, board)?.id.get();
    let every_status_has_one = statuses
        .iter()
        .all(|s| columns.iter().any(|c| c.status_ids.contains(&s.id.get())));
    if !(1..=20).contains(&columns.len()) || (board == main && !every_status_has_one) {
        return Err(fail::invalid(
            "Every status needs a column, and a board has 1 to 20 columns.",
            "Jeder Status braucht eine Spalte, und ein Board hat 1 bis 20 Spalten.",
        ));
    }
    let old = BoardColumn::query()
        .filter(BoardColumn::BOARD_ID.eq(board))
        .all()?;
    for column in old {
        BoardColumn::delete(column.id)?;
    }
    insert_columns(board, columns, &statuses)
}

pub fn set_board_columns(
    project: i64,
    board: i64,
    columns: impl Iterator<Item = ColumnInput>,
) -> Result<()> {
    set_columns(project, Some(board), columns.collect())
}

fn insert_columns(board: i64, columns: Vec<ColumnInput>, statuses: &[Status]) -> Result<()> {
    for (position, wanted) in (0..).zip(columns) {
        let column = BoardColumn::insert(NewBoardColumn {
            board_id: board,
            name: input::name(&wanted.name, 60)?,
            position,
            wip_limit: wanted.wip_limit.filter(|limit| *limit > 0),
        })?;
        let held = statuses
            .iter()
            .filter(|status| wanted.status_ids.contains(&status.id.get()));
        for status in held {
            ColumnStatus::insert(NewColumnStatus {
                column_id: column.id.get(),
                status_id: status.id.get(),
            })?;
        }
    }
    Ok(())
}

fn add_type(project: i64, name: &str, icon: &str, color: &str, level: i32) -> Result<()> {
    if !(0..=2).contains(&level) {
        return Err(fail::invalid(
            "The level is 0, 1 or 2.",
            "Die Ebene ist 0, 1 oder 2.",
        ));
    }
    let position = IssueType::query()
        .filter(IssueType::PROJECT_ID.eq(project))
        .count()?;
    taken(IssueType::insert(NewIssueType {
        project_id: project,
        name: input::name(name, 60)?,
        icon: input::short(icon, 40)?,
        color: input::color(color)?,
        level,
        position: i32::try_from(position).unwrap_or(i32::MAX),
        layout: None,
        origin_id: None,
    }))?;
    Ok(())
}

fn optional_date(text: Option<String>) -> Result<Option<String>> {
    text.filter(|t| !t.is_empty())
        .map(|t| dates::checked_date(&t))
        .transpose()
}

fn add_version(
    project: i64,
    name: &str,
    dates: (Option<String>, Option<String>),
    description: &str,
) -> Result<()> {
    taken(FixVersion::insert(NewFixVersion {
        project_id: project,
        name: input::name(name, 60)?,
        start_date: optional_date(dates.0)?,
        release_date: optional_date(dates.1)?,
        description: input::short(description, 2000)?,
        released: false,
        archived: false,
    }))
    .map(drop)
}

fn publish(mut version: FixVersion, released: bool) -> Result<()> {
    let is_news = released && !version.released;
    version.released = released;
    let version = version.update()?;
    if !is_news {
        return Ok(());
    }
    rules::queue_many(version.project_id, "released", || {
        let held = IssueVersion::query()
            .filter(IssueVersion::VERSION_ID.eq(version.id.get()))
            .all()?;
        let ids = held.iter().map(|row| Id::from(row.issue_id));
        Issue::query().filter(Issue::ID.is_in(ids)).all()
    })
}

fn update_version(
    project: i64,
    id: i64,
    name: &str,
    dates: (Option<String>, Option<String>),
    description: &str,
) -> Result<()> {
    let mut version = version_of(project, id)?;
    version.name = input::name(name, 60)?;
    version.start_date = optional_date(dates.0)?;
    version.release_date = optional_date(dates.1)?;
    version.description = input::short(description, 2000)?;
    taken(version.update()).map(drop)
}

fn add_field(project: i64, name: &str, kind: &str, options: Vec<String>) -> Result<()> {
    let known = ["text", "number", "date", "select", "multiselect", "user"];
    if !known.contains(&kind) || options.len() > 50 {
        return Err(fail::invalid(
            "Choose a known field kind with at most 50 options.",
            "Bitte eine bekannte Feldart mit höchstens 50 Optionen wählen.",
        ));
    }
    taken(CustomField::insert(NewCustomField {
        project_id: project,
        name: input::name(name, 60)?,
        kind: kind.to_owned(),
        options: Json(options),
        origin_id: None,
    }))?;
    Ok(())
}

fn steps(project: i64, change: ConfigChange) -> Result<Option<ConfigChange>> {
    match change {
        ConfigChange::AddStatus { name, category } => add_status(project, &name, &category)?,
        ConfigChange::RenameStatus {
            id,
            name,
            category: kind,
        } => {
            let mut status = status_of(project, id)?;
            status.name = input::name(&name, 60)?;
            status.category = category(&kind)?;
            taken(status.update())?;
        }
        ConfigChange::DeleteStatus { id } => delete_status(project, id)?,
        ConfigChange::AddTransition {
            name,
            type_id: kind,
            from_status_id: from,
            to_status_id: to,
        } => workflow::add(
            project,
            &Step {
                name,
                kind,
                from,
                to,
            },
        )?,
        ConfigChange::RemoveTransition { id } => workflow::remove(project, id)?,
        ConfigChange::OwnWorkflow { type_id, own } => workflow::separate(project, type_id, own)?,
        ConfigChange::SetGate { id, gate } => gate::set(project, id, gate)?,
        ConfigChange::SetColumns { columns, board } => set_columns(project, board, columns)?,
        other => return Ok(Some(other)),
    }
    Ok(None)
}

fn catalogue(project: i64, change: ConfigChange) -> Result<()> {
    match change {
        ConfigChange::AddType {
            name,
            icon,
            color,
            level,
        } => add_type(project, &name, &icon, &color, level),
        ConfigChange::EditType { id, name, layout } => layout::set(project, id, &name, layout),
        ConfigChange::DeleteType { id } => delete_type(project, id),
        ConfigChange::SetSecurity { level } => secrecy::set(project, &level),
        ConfigChange::DeleteSecurity { id } => secrecy::remove(project, id),
        ConfigChange::AddComponent { name } => taken(Component::insert(NewComponent {
            project_id: project,
            name: input::name(&name, 60)?,
            description: None,
            lead_id: None,
            assigns: None,
        }))
        .map(drop),
        ConfigChange::EditComponent {
            id,
            name,
            description,
            lead_id,
            assigns,
        } => edit_component(project, id, (&name, &description), lead_id, assigns),
        ConfigChange::DeleteComponent { id } => Component::delete(component_of(project, id)?.id),
        ConfigChange::AddField {
            name,
            kind,
            options,
        } => add_field(project, &name, &kind, options),
        ConfigChange::DeleteField { id } => CustomField::delete(
            owned(CustomField::find(Id::from(id))?.filter(|f| f.project_id == project))?.id,
        ),
        other => release(project, other),
    }
}

fn component_of(project: i64, id: i64) -> Result<Component> {
    owned(Component::find(Id::from(id))?.filter(|c| c.project_id == project))
}

fn edit_component(
    project: i64,
    id: i64,
    (name, description): (&str, &str),
    lead: Option<String>,
    assigns: bool,
) -> Result<()> {
    let mut component = component_of(project, id)?;
    component.name = input::name(name, 60)?;
    component.description = Some(input::short(description, 500)?);
    if component.lead_id != lead {
        component.lead_id = lead
            .map(|person| crate::issue::fields::assignee(project, &person))
            .transpose()?;
    }
    component.assigns = Some(assigns && component.lead_id.is_some());
    taken(component.update()).map(drop)
}

fn release(project: i64, change: ConfigChange) -> Result<()> {
    match change {
        ConfigChange::AddVersion {
            name,
            start_date,
            release_date,
            description,
        } => add_version(project, &name, (start_date, release_date), &description),
        ConfigChange::UpdateVersion {
            id,
            name,
            start_date,
            release_date,
            description,
        } => update_version(project, id, &name, (start_date, release_date), &description),
        ConfigChange::ReleaseVersion { id, released } => {
            publish(version_of(project, id)?, released)
        }
        ConfigChange::ArchiveVersion { id, archived } => {
            let mut version = version_of(project, id)?;
            version.archived = archived;
            version.update().map(drop)
        }
        ConfigChange::DeleteVersion { id } => FixVersion::delete(version_of(project, id)?.id),
        _ => Err(fail::not_found()),
    }
}

pub fn apply(project: i64, change: ConfigChange) -> Result<()> {
    access::require(project, Level::Admin)?;
    let change = match change {
        ConfigChange::Follow { project: source } => {
            let source = source.map(|key| directory::resolve(&key)).transpose()?;
            sharing::follow(project, source)?;
            return signals::members_changed(project);
        }
        change => change,
    };
    let is_shared = change.is_shared();
    if is_shared {
        sharing::own_settings(project)?;
    }
    if let Some(rest) = steps(project, change)? {
        catalogue(project, rest)?;
    }
    if is_shared {
        sharing::pass_on(project)?;
    }
    signals::members_changed(project)
}
