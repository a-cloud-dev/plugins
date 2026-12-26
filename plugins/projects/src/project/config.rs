use acloud::prelude::*;
use acloud::serde_json::Value;

use super::members::{self, MemberView, Person};
use crate::access::{self, Level};
use crate::planning::sprints::SprintView;
use crate::project::boards;
use crate::project::gate::Gate;
use crate::project::layout::Layout;
use crate::tables::{Board, FixVersion, IssueType};
use crate::tables::{Sprint, Status, Transition};
use crate::{once, secrecy};

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct TypeView {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub level: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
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

impl From<Status> for StatusView {
    fn from(status: Status) -> Self {
        Self {
            id: status.id.get(),
            project_id: status.project_id,
            name: status.name,
            category: status.category,
            position: status.position,
        }
    }
}

#[acloud::data]
pub struct Looks {
    pub types: Vec<TypeView>,
    pub statuses: Vec<StatusView>,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase")]
pub struct TransitionView {
    pub id: i64,
    pub type_id: Option<i64>,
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
#[serde(rename_all = "camelCase")]
pub struct ComponentView {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub lead_id: Option<String>,
    pub assigns: Option<bool>,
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
pub struct SecurityView {
    pub id: i64,
    pub name: String,
    pub standard: bool,
    pub least: Option<i32>,
    pub people: Vec<Person>,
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
    pub security: Vec<SecurityView>,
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
            type_id: t.type_id,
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
    if let Some(found) = once::get(&format!("columns_of:{board}")) {
        return Ok(found);
    }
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

pub fn versions(projects: &[i64]) -> Result<Vec<FixVersion>> {
    let mut found = FixVersion::query()
        .filter(FixVersion::PROJECT_ID.is_in(projects.to_vec()))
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

const CATALOGUE: &str = r#"SELECT jsonb_build_object(
  'types', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', t."id", 'name', t."name", 'icon', t."icon",
      'color', t."color", 'level', t."level", 'layout', t."layout") ORDER BY t."position", t."id"), '[]'::jsonb)
    FROM "issue_type" t WHERE t."project_id" = $1),
  'statuses', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', s."id", 'projectId', s."project_id",
      'name', s."name", 'category', s."category", 'position', s."position") ORDER BY s."position", s."id"), '[]'::jsonb)
    FROM "status" s WHERE s."project_id" = $1),
  'transitions', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', w."id", 'name', w."name",
      'typeId', w."type_id", 'fromStatusId', w."from_status_id", 'toStatusId', w."to_status_id", 'gate', w."gate") ORDER BY w."id"), '[]'::jsonb)
    FROM "transition" w WHERE w."project_id" = $1),
  'components', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', c."id", 'name', c."name", 'description', c."description", 'leadId', c."lead_id", 'assigns', c."assigns") ORDER BY c."name"), '[]'::jsonb)
    FROM "component" c WHERE c."project_id" = $1),
  'versions', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', v."id", 'name', v."name",
      'startDate', v."start_date", 'releaseDate', v."release_date", 'description', v."description",
      'released', v."released", 'archived', v."archived")
      ORDER BY v."archived", v."released", coalesce(v."release_date", '~'), v."id"), '[]'::jsonb)
    FROM "fix_version" v WHERE v."project_id" = $1),
  'fields', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', f."id", 'name', f."name", 'kind', f."kind",
      'options', f."options") ORDER BY f."id"), '[]'::jsonb)
    FROM "custom_field" f WHERE f."project_id" = $1),
  'boards', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', b."id", 'project_id', b."project_id", 'name', b."name",
      'kind', b."kind", 'query', b."query", 'settings', b."settings", 'position', b."position") ORDER BY b."position", b."id"), '[]'::jsonb)
    FROM "board" b WHERE b."project_id" = $1),
  'columns', (SELECT coalesce(jsonb_agg(jsonb_build_object('board', k."board_id", 'id', k."id", 'name', k."name",
      'position', k."position", 'wipLimit', k."wip_limit", 'statusIds', (SELECT coalesce(jsonb_agg(h."status_id" ORDER BY h."id"), '[]'::jsonb)
        FROM "column_status" h WHERE h."column_id" = k."id")) ORDER BY k."position"), '[]'::jsonb)
    FROM "board_column" k JOIN "board" o ON o."id" = k."board_id" WHERE o."project_id" = $1),
  'sprints', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', n."id", 'projectId', n."project_id", 'name', n."name",
      'goal', n."goal", 'state', n."state", 'startsAt', n."starts_at", 'endsAt', n."ends_at", 'completedAt', n."completed_at",
      'committedPoints', n."committed_points", 'completedPoints', n."completed_points", 'capacity', n."capacity") ORDER BY n."id"), '[]'::jsonb)
    FROM "sprint" n WHERE n."project_id" = $1 AND n."state" <> 'closed'))"#;

#[acloud::data]
struct HeldColumn {
    board: i64,
    #[serde(flatten)]
    view: ColumnView,
}

#[acloud::data]
struct Catalogue {
    types: Vec<TypeView>,
    statuses: Vec<StatusView>,
    transitions: Vec<TransitionView>,
    components: Vec<ComponentView>,
    versions: Vec<VersionView>,
    fields: Vec<FieldView>,
    boards: Vec<Board>,
    columns: Vec<HeldColumn>,
    sprints: Vec<SprintView>,
}

fn catalogue(project: i64) -> Result<Catalogue> {
    let found: Option<(Json<Catalogue>,)> = acloud::db::statement(CATALOGUE).bind(project).one()?;
    let (Json(found),) = found.ok_or_else(crate::fail::not_found)?;
    Ok(found)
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
            layout: None,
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
        .map(StatusView::from)
        .collect())
}

pub fn looks(projects: &[i64]) -> Result<Looks> {
    let types = IssueType::query()
        .filter(IssueType::PROJECT_ID.is_in(projects.to_vec()))
        .all()?;
    let statuses = Status::query()
        .filter(Status::PROJECT_ID.is_in(projects.to_vec()))
        .all()?;
    Ok(Looks {
        types: types
            .into_iter()
            .map(|t| TypeView {
                id: t.id.get(),
                name: t.name,
                icon: t.icon,
                color: t.color,
                level: t.level,
                layout: None,
            })
            .collect(),
        statuses: statuses.into_iter().map(StatusView::from).collect(),
    })
}

pub fn view(project: i64) -> Result<ConfigView> {
    once::of(format!("config:{project}"), || read(project))
}

fn read(project: i64) -> Result<ConfigView> {
    let level = access::require(project, Level::Viewer)?;
    let mut found = catalogue(project)?;
    let columns = keep(project, &mut found);
    Ok(ConfigView {
        types: found.types,
        transitions: found.transitions,
        columns,
        statuses: found.statuses,
        components: found.components,
        versions: found.versions,
        fields: found.fields,
        members: Vec::new(),
        sprints: found.sprints,
        security: secrecy::views(project, level == Level::Admin)?,
    })
}

fn keep(project: i64, found: &mut Catalogue) -> Vec<ColumnView> {
    let mut main = Vec::new();
    for (at, board) in found.boards.iter().enumerate() {
        let id = board.id.get();
        let of_board = found.columns.iter().filter(|column| column.board == id);
        let columns: Vec<ColumnView> = of_board.map(|column| column.view.clone()).collect();
        if at == 0 {
            main.clone_from(&columns);
        }
        once::put(format!("columns_of:{id}"), columns);
    }
    once::put(format!("transitions:{project}"), found.transitions.clone());
    once::put(format!("columns:{project}"), main.clone());
    once::put(
        format!("boards:{project}"),
        std::mem::take(&mut found.boards),
    );
    main
}

pub fn full(project: i64) -> Result<ConfigView> {
    let mut found = view(project)?;
    if access::require(project, Level::Viewer)? == Level::Admin {
        found.members = members::list(project)?;
    }
    Ok(found)
}
