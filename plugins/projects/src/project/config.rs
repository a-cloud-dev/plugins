use acloud::prelude::*;
use acloud::serde_json::Value;

use super::members::{self, MemberView};
use crate::access::{self, Level};
use crate::once;
use crate::planning::sprints::SprintView;
use crate::project::boards;
use crate::project::gate::Gate;
use crate::tables::{Component, CustomField, FixVersion, IssueType};
use crate::tables::{Sprint, Status, Transition};

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct TypeView {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub level: i32,
}

#[acloud::data]
#[derive(Clone)]
pub struct StatusView {
    pub id: i64,
    #[serde(rename = "projectId")]
    pub project_id: i64,
    pub name: String,
    pub category: String,
    pub position: i32,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransitionView {
    pub id: i64,
    pub name: String,
    pub from_status_id: Option<i64>,
    pub to_status_id: i64,
    pub gate: Option<Gate>,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct ColumnView {
    pub id: i64,
    pub name: String,
    pub position: i32,
    pub wip_limit: Option<i32>,
    pub status_ids: Vec<i64>,
}

#[acloud::data]
#[derive(Clone)]
pub struct ComponentView {
    pub id: i64,
    pub name: String,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct VersionView {
    pub id: i64,
    pub name: String,
    pub start_date: Option<String>,
    pub release_date: Option<String>,
    pub description: String,
    pub released: bool,
    pub archived: bool,
}

#[acloud::data]
#[derive(Clone)]
pub struct FieldView {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub options: Value,
}

#[acloud::data]
#[derive(Clone)]
pub struct ConfigView {
    pub types: Vec<TypeView>,
    pub statuses: Vec<StatusView>,
    pub transitions: Vec<TransitionView>,
    pub columns: Vec<ColumnView>,
    pub components: Vec<ComponentView>,
    pub versions: Vec<VersionView>,
    pub fields: Vec<FieldView>,
    pub members: Vec<MemberView>,
    pub sprints: Vec<SprintView>,
}

pub fn types(project: i64) -> Result<Vec<IssueType>> {
    IssueType::query()
        .filter(IssueType::PROJECT_ID.eq(project))
        .order_by("position")
        .order_by("id")
        .all()
}

pub fn statuses(project: i64) -> Result<Vec<Status>> {
    Status::query()
        .filter(Status::PROJECT_ID.eq(project))
        .order_by("position")
        .order_by("id")
        .all()
}

pub fn transitions(project: i64) -> Result<Vec<TransitionView>> {
    once::of(format!("transitions:{project}"), || {
        read_transitions(project)
    })
}

fn read_transitions(project: i64) -> Result<Vec<TransitionView>> {
    Ok(Transition::query()
        .filter(Transition::PROJECT_ID.eq(project))
        .order_by("id")
        .all()?
        .into_iter()
        .map(|t| TransitionView {
            id: t.id.get(),
            name: t.name,
            from_status_id: t.from_status_id,
            to_status_id: t.to_status_id,
            gate: t.gate.map(|gate| gate.0),
        })
        .collect())
}

pub fn columns(project: i64) -> Result<Vec<ColumnView>> {
    once::of(format!("columns:{project}"), || read_columns(project))
}

fn read_columns(project: i64) -> Result<Vec<ColumnView>> {
    columns_of(boards::main(project)?.id.get())
}

pub fn columns_of(board: i64) -> Result<Vec<ColumnView>> {
    Ok(boards::columns(board)?
        .into_iter()
        .map(|(c, status_ids)| ColumnView {
            status_ids,
            id: c.id.get(),
            name: c.name,
            position: c.position,
            wip_limit: c.wip_limit,
        })
        .collect())
}

fn components(project: i64) -> Result<Vec<ComponentView>> {
    Ok(Component::query()
        .filter(Component::PROJECT_ID.eq(project))
        .order_by("name")
        .all()?
        .into_iter()
        .map(|c| ComponentView {
            id: c.id.get(),
            name: c.name,
        })
        .collect())
}

pub fn versions(project: i64) -> Result<Vec<FixVersion>> {
    let mut found = FixVersion::query()
        .filter(FixVersion::PROJECT_ID.eq(project))
        .all()?;
    found.sort_by(|a, b| {
        let key = |v: &FixVersion| {
            let date = v.release_date.clone().unwrap_or_else(|| "~".to_owned());
            (v.archived, v.released, date, v.id)
        };
        key(a).cmp(&key(b))
    });
    Ok(found)
}

fn version_view(v: FixVersion) -> VersionView {
    VersionView {
        id: v.id.get(),
        name: v.name,
        start_date: v.start_date,
        release_date: v.release_date,
        description: v.description,
        released: v.released,
        archived: v.archived,
    }
}

fn fields(project: i64) -> Result<Vec<FieldView>> {
    Ok(CustomField::query()
        .filter(CustomField::PROJECT_ID.eq(project))
        .order_by("id")
        .all()?
        .into_iter()
        .map(|f| FieldView {
            id: f.id.get(),
            name: f.name,
            kind: f.kind,
            options: Value::from(f.options.0),
        })
        .collect())
}

pub fn open_sprints(project: i64) -> Result<Vec<SprintView>> {
    Ok(Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.ne("closed".to_owned()))
        .order_by("id")
        .all()?
        .into_iter()
        .map(SprintView::from)
        .collect())
}

pub fn type_views(projects: &[i64]) -> Result<Vec<TypeView>> {
    Ok(IssueType::query()
        .filter(IssueType::PROJECT_ID.is_in(projects.iter().copied()))
        .order_by("position")
        .order_by("id")
        .all()?
        .into_iter()
        .map(|t| TypeView {
            id: t.id.get(),
            name: t.name,
            icon: t.icon,
            color: t.color,
            level: t.level,
        })
        .collect())
}

pub fn status_views(projects: &[i64]) -> Result<Vec<StatusView>> {
    Ok(Status::query()
        .filter(Status::PROJECT_ID.is_in(projects.iter().copied()))
        .order_by("position")
        .order_by("id")
        .all()?
        .into_iter()
        .map(|s| StatusView {
            project_id: s.project_id,
            id: s.id.get(),
            name: s.name,
            category: s.category,
            position: s.position,
        })
        .collect())
}

pub fn view(project: i64) -> Result<ConfigView> {
    once::of(format!("config:{project}"), || read(project))
}

fn read(project: i64) -> Result<ConfigView> {
    let level = access::require(project, Level::Viewer)?;
    let members = match level {
        Level::Admin => members::list(project)?,
        _ => Vec::new(),
    };
    Ok(ConfigView {
        types: type_views(&[project])?,
        transitions: transitions(project)?,
        columns: columns(project)?,
        statuses: status_views(&[project])?,
        components: components(project)?,
        versions: versions(project)?.into_iter().map(version_view).collect(),
        fields: fields(project)?,
        members,
        sprints: open_sprints(project)?,
    })
}
