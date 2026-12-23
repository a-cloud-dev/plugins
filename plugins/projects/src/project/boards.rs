use acloud::http::Json;
use acloud::prelude::*;

use crate::fail;
use crate::tables::{Board, BoardColumn, BoardSettings, ColumnStatus, NewBoard, Project};

pub fn create(project: &Project) -> Result<Board> {
    Board::insert(NewBoard {
        project_id: Some(project.id.get()),
        name: project.name.clone(),
        kind: project.kind.clone(),
        query: String::new(),
        settings: Json(BoardSettings::default()),
        position: 0,
    })
}

pub fn of(project: i64) -> Result<Vec<Board>> {
    crate::once::of(format!("boards:{project}"), || read(project))
}

fn read(project: i64) -> Result<Vec<Board>> {
    Board::query()
        .filter(Board::PROJECT_ID.eq(Some(project)))
        .order_by("position")
        .order_by("id")
        .all()
}

pub fn main(project: i64) -> Result<Board> {
    one(project, None)
}

pub fn one(project: i64, wanted: Option<i64>) -> Result<Board> {
    of(project)?
        .into_iter()
        .find(|board| wanted.is_none_or(|id| board.id.get() == id))
        .ok_or_else(fail::not_found)
}

pub fn columns(board: i64) -> Result<Vec<(BoardColumn, Vec<i64>)>> {
    let columns = BoardColumn::query()
        .filter(BoardColumn::BOARD_ID.eq(board))
        .order_by("position")
        .all()?;
    let held = ColumnStatus::query()
        .filter(ColumnStatus::COLUMN_ID.is_in(columns.iter().map(|column| column.id.get())))
        .order_by("id")
        .all()?;
    Ok(columns
        .into_iter()
        .map(|column| {
            let of_column = held.iter().filter(|h| h.column_id == column.id.get());
            let statuses = of_column.map(|h| h.status_id).collect();
            (column, statuses)
        })
        .collect())
}
