use acloud::http::Json;
use acloud::prelude::*;

use crate::access::{self, Level};
use crate::tables::{BoardColumn, Component, CustomField, FixVersion, Issue, IssueType};
use crate::tables::{NewBoardColumn, NewComponent, NewCustomField, NewFixVersion};
use crate::tables::{NewIssueType, NewStatus, NewTransition, Status, Transition};
use crate::{dates, fail, input, signals};

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ColumnInput {
    pub name: String,
    #[serde(default)]
    pub wip_limit: Option<i32>,
    #[serde(default)]
    pub status_ids: Vec<i64>,
}

#[acloud::data]
#[serde(tag = "action", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ConfigChange {
    AddStatus {
        name: String,
        category: String,
    },
    RenameStatus {
        id: i64,
        name: String,
        category: String,
    },
    DeleteStatus {
        id: i64,
    },
    AddTransition {
        name: String,
        #[serde(default)]
        from_status_id: Option<i64>,
        to_status_id: i64,
    },
    RemoveTransition {
        id: i64,
    },
    SetColumns {
        columns: Vec<ColumnInput>,
    },
    AddType {
        name: String,
        icon: String,
        color: String,
        level: i32,
    },
    DeleteType {
        id: i64,
    },
    AddComponent {
        name: String,
    },
    DeleteComponent {
        id: i64,
    },
    AddVersion {
        name: String,
        #[serde(default)]
        release_date: Option<String>,
    },
    ReleaseVersion {
        id: i64,
        released: bool,
    },
    DeleteVersion {
        id: i64,
    },
    UpdateVersion {
        id: i64,
        name: String,
        #[serde(default)]
        start_date: Option<String>,
        #[serde(default)]
        release_date: Option<String>,
        description: String,
    },
    ArchiveVersion {
        id: i64,
        archived: bool,
    },
    AddField {
        name: String,
        kind: String,
        #[serde(default)]
        options: Vec<String>,
    },
    DeleteField {
        id: i64,
    },
}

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
        column_id: None,
    }))?;
    Ok(())
}

fn add_transition(project: i64, name: &str, from: Option<i64>, to: i64) -> Result<()> {
    if let Some(from) = from {
        status_of(project, from)?;
    }
    status_of(project, to)?;
    taken(Transition::insert(NewTransition {
        project_id: project,
        name: input::name(name, 60)?,
        from_status_id: from,
        to_status_id: to,
    }))?;
    Ok(())
}

fn set_columns(project: i64, columns: Vec<ColumnInput>) -> Result<()> {
    let statuses = crate::project::config::statuses(project)?;
    let every_status_has_one = statuses
        .iter()
        .all(|s| columns.iter().any(|c| c.status_ids.contains(&s.id.get())));
    if !(1..=20).contains(&columns.len()) || !every_status_has_one {
        return Err(fail::invalid(
            "Every status needs a column, and a board has 1 to 20 columns.",
            "Jeder Status braucht eine Spalte, und ein Board hat 1 bis 20 Spalten.",
        ));
    }
    let old = BoardColumn::query()
        .filter(BoardColumn::PROJECT_ID.eq(project))
        .all()?;
    for column in old {
        BoardColumn::delete(column.id)?;
    }
    insert_columns(project, columns, statuses)
}

fn insert_columns(project: i64, columns: Vec<ColumnInput>, statuses: Vec<Status>) -> Result<()> {
    let mut statuses = statuses;
    for (position, wanted) in (0..).zip(columns) {
        let column = BoardColumn::insert(NewBoardColumn {
            project_id: project,
            name: input::name(&wanted.name, 60)?,
            position,
            wip_limit: wanted.wip_limit.filter(|limit| *limit > 0),
        })?;
        for status in &mut statuses {
            if wanted.status_ids.contains(&status.id.get()) {
                status.column_id = Some(column.id.get());
            }
        }
    }
    for status in statuses {
        Status {
            column_id: status.column_id,
            ..Status::get(status.id)?
        }
        .update()?;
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
    }))?;
    Ok(())
}

fn optional_date(text: Option<String>) -> Result<Option<String>> {
    text.filter(|t| !t.is_empty())
        .map(|t| dates::checked_date(&t))
        .transpose()
}

fn add_version(project: i64, name: &str, release_date: Option<String>) -> Result<()> {
    taken(FixVersion::insert(NewFixVersion {
        project_id: project,
        name: input::name(name, 60)?,
        start_date: None,
        release_date: optional_date(release_date)?,
        description: String::new(),
        released: false,
        archived: false,
    }))?;
    Ok(())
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
    }))?;
    Ok(())
}

fn workflow(project: i64, change: ConfigChange) -> Result<Option<ConfigChange>> {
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
            from_status_id,
            to_status_id,
        } => add_transition(project, &name, from_status_id, to_status_id)?,
        ConfigChange::RemoveTransition { id } => {
            Transition::delete(
                owned(Transition::find(Id::from(id))?.filter(|t| t.project_id == project))?.id,
            )?
        }
        ConfigChange::SetColumns { columns } => set_columns(project, columns)?,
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
        ConfigChange::DeleteType { id } => delete_type(project, id),
        ConfigChange::AddComponent { name } => taken(Component::insert(NewComponent {
            project_id: project,
            name: input::name(&name, 60)?,
        }))
        .map(drop),
        ConfigChange::DeleteComponent { id } => {
            Component::delete(
                owned(Component::find(Id::from(id))?.filter(|c| c.project_id == project))?.id,
            )
        }
        ConfigChange::AddField {
            name,
            kind,
            options,
        } => add_field(project, &name, &kind, options),
        ConfigChange::DeleteField { id } => {
            CustomField::delete(
                owned(CustomField::find(Id::from(id))?.filter(|f| f.project_id == project))?.id,
            )
        }
        other => release(project, other),
    }
}

fn release(project: i64, change: ConfigChange) -> Result<()> {
    match change {
        ConfigChange::AddVersion { name, release_date } => {
            add_version(project, &name, release_date)
        }
        ConfigChange::UpdateVersion {
            id,
            name,
            start_date,
            release_date,
            description,
        } => update_version(project, id, &name, (start_date, release_date), &description),
        ConfigChange::ReleaseVersion { id, released } => {
            let mut version = version_of(project, id)?;
            version.released = released;
            version.update().map(drop)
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
    if let Some(rest) = workflow(project, change)? {
        catalogue(project, rest)?;
    }
    signals::members_changed(project)
}
