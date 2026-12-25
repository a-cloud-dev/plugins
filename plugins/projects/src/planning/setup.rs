use acloud::http::Json;
use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::more;
use crate::project::config::{self, ColumnView};
use crate::project::{boards, change};
use crate::search;
use crate::tables::{Board, BoardSettings, NamedQuery, NewBoard, Project};
use crate::{fail, input};

const MOST_BOARDS: usize = 20;
const MOST_QUERIES: usize = 10;
const LANES: [&str; 6] = ["none", "assignee", "priority", "epic", "parent", "query"];
const COLOURS: [&str; 5] = ["none", "type", "priority", "assignee", "query"];
const SIGNALS: [&str; 10] = [
    "red", "orange", "amber", "green", "teal", "blue", "indigo", "violet", "pink", "gray",
];
const CARD_FIELDS: [&str; 13] = [
    "priority",
    "points",
    "start",
    "due",
    "parent",
    "labels",
    "age",
    "updated",
    "components",
    "versions",
    "sprint",
    "team",
    "reporter",
];
const MOST_OWN: usize = 3;
const LONGEST_NAME: usize = 260;

#[acloud::data]
#[derive(Clone)]
pub struct BoardRef {
    pub id: i64,
    pub name: String,
    pub kind: String,
}

#[acloud::data]
#[derive(Clone)]
pub struct BoardView {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub query: String,
    pub settings: BoardSettings,
}

#[acloud::data]
#[derive(Clone)]
pub struct BoardInput {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub settings: BoardSettings,
}

pub fn view(board: &Board) -> BoardView {
    BoardView {
        id: board.id.get(),
        name: board.name.clone(),
        kind: board.kind.clone(),
        query: board.query.clone(),
        settings: board.settings.0.clone(),
    }
}

pub fn list(project: i64) -> Result<Vec<BoardRef>> {
    access::require(project, Level::Viewer)?;
    Ok(boards::of(project)?
        .into_iter()
        .map(|board| BoardRef {
            id: board.id.get(),
            name: board.name,
            kind: board.kind,
        })
        .collect())
}

fn unknown() -> Error {
    fail::invalid(
        "This board setting does not exist.",
        "Diese Board-Einstellung gibt es nicht.",
    )
}

fn named(queries: Vec<NamedQuery>) -> Result<Vec<NamedQuery>> {
    if queries.len() > MOST_QUERIES {
        return Err(fail::invalid(
            "A board has at most 10 of these.",
            "Ein Board hat davon höchstens 10.",
        ));
    }
    queries
        .into_iter()
        .map(|entry| {
            let signal = entry.signal.as_deref();
            if signal.is_some_and(|signal| !SIGNALS.contains(&signal)) {
                return Err(unknown());
            }
            search::check(&entry.query)?;
            Ok(NamedQuery {
                name: input::name(&entry.name, 60)?,
                query: entry.query,
                signal: entry.signal,
            })
        })
        .collect()
}

fn are_known(fields: &[String]) -> bool {
    let (own, plain): (Vec<&String>, Vec<&String>) = fields
        .iter()
        .partition(|field| field.starts_with(more::OWN));
    own.len() <= MOST_OWN
        && own.iter().all(|field| field.len() <= LONGEST_NAME)
        && plain
            .iter()
            .all(|field| CARD_FIELDS.contains(&field.as_str()))
}

fn checked(wanted: BoardInput) -> Result<BoardInput> {
    let settings = wanted.settings;
    let known = ["scrum", "kanban"].contains(&wanted.kind.as_str())
        && LANES.contains(&settings.swimlane.as_str())
        && COLOURS.contains(&settings.colour_by.as_str())
        && are_known(&settings.card_fields);
    if !known {
        return Err(unknown());
    }
    if !wanted.query.trim().is_empty() {
        search::check(&wanted.query)?;
    }
    Ok(BoardInput {
        name: input::name(&wanted.name, 80)?,
        kind: wanted.kind,
        query: wanted.query.trim().to_owned(),
        settings: BoardSettings {
            quick_filters: named(settings.quick_filters)?,
            lanes: named(settings.lanes)?,
            colours: named(settings.colours)?,
            ..settings
        },
    })
}

pub fn add(project: i64, wanted: BoardInput) -> Result<BoardView> {
    access::require(project, Level::Admin)?;
    let held = boards::of(project)?;
    if held.len() >= MOST_BOARDS {
        return Err(fail::invalid(
            "A project has at most 20 boards.",
            "Ein Projekt hat höchstens 20 Boards.",
        ));
    }
    let wanted = checked(wanted)?;
    let position = held.iter().map(|board| board.position).max().unwrap_or(0);
    let board = Board::insert(NewBoard {
        project_id: Some(project),
        name: wanted.name,
        kind: wanted.kind,
        query: wanted.query,
        settings: Json(wanted.settings),
        position: position + 1,
    })?;
    let columns = config::columns(project)?;
    change::set_board_columns(project, board.id.get(), columns.into_iter().map(Into::into))?;
    Ok(view(&board))
}

pub fn save(project: i64, id: i64, wanted: BoardInput) -> Result<BoardView> {
    access::require(project, Level::Admin)?;
    let mut board = boards::one(project, Some(id))?;
    let wanted = checked(wanted)?;
    board.name = wanted.name;
    board.kind = wanted.kind;
    board.query = wanted.query;
    board.settings = Json(wanted.settings);
    board.update()?;
    Ok(view(&board))
}

pub fn remove(project: i64, id: i64) -> Result<()> {
    access::require(project, Level::Admin)?;
    let board = boards::one(project, Some(id))?;
    if boards::main(project)?.id == board.id {
        return Err(fail::invalid(
            "The first board of a project stays.",
            "Das erste Board eines Projekts bleibt.",
        ));
    }
    Board::delete(board.id)
}

pub fn columns(board: &Board, project: &Project) -> Result<Vec<ColumnView>> {
    if board.id == boards::main(project.id.get())?.id {
        return config::columns(project.id.get());
    }
    config::columns_of(board.id.get())
}
