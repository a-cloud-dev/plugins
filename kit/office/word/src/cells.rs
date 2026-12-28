use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{Value, json};
use wordcraft_engine::cmd::table::selected_cells;
use wordcraft_engine::doc::props::VMerge;
use wordcraft_engine::doc::{Block, Cell, Paragraph, Path, Pos, StoryRef, Table};

use wordcraft_engine::Selection;

use crate::Editor;

pub const CELLS: &str = "surface.deleteCells";

const DELETE: &str = "table.deleteCells";
const MERGED: &str = "Merged cells are in the way";

type Places = Vec<(usize, usize)>;

fn is_empty(cell: &Cell) -> bool {
    matches!(cell.blocks.as_slice(), [only] if only.as_para().is_some_and(|only| only.text.is_empty()))
}

fn emptied(cell: &mut Cell) {
    let mut left = Paragraph::new();
    if let Some(last) = cell.blocks.iter().rev().find_map(|block| block.as_para()) {
        left.props = last.props.clone();
        left.mark = last.mark.clone();
    }
    cell.blocks = vec![Arc::new(Block::Para(left))];
}

fn moved(from: &Cell, to: &mut Cell) {
    let props = to.props.clone();
    *to = from.clone();
    to.props.width = props.width;
    to.props.width_pct = props.width_pct;
}

fn move_left(table: &mut Table, places: &Places) {
    let mut gone: Vec<usize> = Vec::new();
    for (index, row) in table.rows.iter_mut().enumerate() {
        let of_row = |cell: usize| places.contains(&(index, cell));
        if !row.cells.is_empty() && (0..row.cells.len()).all(of_row) {
            gone.push(index);
            continue;
        }
        let mut cell = 0;
        row.cells.retain(|_| {
            cell += 1;
            !of_row(cell - 1)
        });
    }
    let last = gone.len() == table.rows.len();
    for row in gone.into_iter().skip(usize::from(last)).rev() {
        table.delete_row(row);
    }
    if last && let Some(row) = table.rows.first_mut() {
        row.cells.truncate(1);
        row.cells.iter_mut().for_each(emptied);
    }
}

fn column(table: &Table, start: usize, span: usize, top: usize) -> Option<Places> {
    (top..table.rows.len())
        .map(|row| {
            let cell = table.cell_at_grid(row, start)?;
            let held = table.rows.get(row)?.cells.get(cell)?;
            let same = table.grid_col(row, cell) == start && held.span() == span;
            (same && held.props.vmerge == VMerge::None).then_some((row, cell))
        })
        .collect()
}

fn cell(table: &mut Table, (row, cell): (usize, usize)) -> Option<&mut Cell> {
    table.rows.get_mut(row)?.cells.get_mut(cell)
}

fn move_up(table: &mut Table, places: &Places) -> Option<()> {
    let mut columns: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for &(row, index) in places {
        let span = cell(table, (row, index))?.span();
        let key = (table.grid_col(row, index), span);
        let top = columns.entry(key).or_insert(row);
        *top = row.min(*top);
    }
    for ((start, span), top) in columns {
        let line = column(table, start, span, top)?;
        let kept: Vec<Cell> = line
            .iter()
            .filter(|place| !places.contains(place))
            .filter_map(|place| cell(table, *place).cloned())
            .collect();
        for (index, place) in line.iter().enumerate() {
            let to = cell(table, *place)?;
            match kept.get(index) {
                Some(from) => moved(from, to),
                None => emptied(to),
            }
        }
    }
    Some(())
}

impl Editor {
    pub(crate) fn delete_cells(&mut self, params: &Value) -> Result<Value, String> {
        let focus = &self.session.sel.focus;
        let story = focus.story;
        let (path, ..) = focus.path.cell().ok_or("the cursor isn't in a table")?;
        self.may_change_table(DELETE, story, &path)?;
        let mut places = selected_cells(&self.session);
        let mut table = self.session.doc.table(story, &path).cloned();
        let table = table.as_mut().ok_or("the cursor isn't in a table")?;
        places.retain(|place| cell(table, *place).is_some());
        let first = places.iter().min().copied().unwrap_or_default();
        let filled = places
            .iter()
            .any(|place| cell(table, *place).is_some_and(|cell| !is_empty(cell)));
        if !filled {
            self.may_change_untracked()?;
        }
        if params["up"] == true {
            move_up(table, &places).ok_or(MERGED)?;
        } else {
            move_left(table, &places);
        }
        let mark = self.session.undo_mark();
        if filled {
            self.clear_cells(places.len())?;
        }
        self.repaint = true;
        let tracks = self.must_track() || self.session.doc.settings.track_changes;
        if !(filled && tracks) {
            self.session.checkpoint("Delete Cells");
            let held = self.session.doc.table_mut(story, &path);
            *held.map_err(|error| error.to_string())? = std::mem::take(table);
            self.session.sel = Selection::caret(self.start_of(story, &path, first));
            self.session.touch();
        }
        self.session.merge_undo_since(mark);
        Ok(json!({ "value": null, "requests": std::mem::take(&mut self.session.ui_requests) }))
    }

    fn clear_cells(&mut self, count: usize) -> Result<(), String> {
        let mut run = |id: &str| {
            let done = self.session.run(id, &json!({}));
            done.map(|_| ()).map_err(|error| error.to_string())
        };
        if count == 1 {
            run("table.selectCell")?;
        }
        run("text.delete")
    }

    fn start_of(&self, story: StoryRef, table: &Path, (row, cell): (usize, usize)) -> Pos {
        let mut path = table.0.clone();
        path.extend([row as u32, cell as u32, 0]);
        let path = Path(path);
        self.session.doc.clamp(&Pos {
            story,
            path,
            off: 0,
        })
    }
}
