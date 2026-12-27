use serde_json::{Value, json};
use wordcraft_engine::cmd::table_mouse::{Spot, spots};
use wordcraft_engine::cmd::table_resize::{Edge, REACH, ResizeTarget, borders};
use wordcraft_geom::Rect;

use crate::Editor;

pub const TABLES: &str = "surface.tables";

fn edge(edge: Edge) -> (&'static str, usize) {
    match edge {
        Edge::Column(line) => ("column", line),
        Edge::Row(row) => ("row", row),
        Edge::Corner => ("scale", 0),
    }
}

fn spot(spot: Spot) -> Option<(&'static str, usize)> {
    match spot {
        Spot::Handle => Some(("whole", 0)),
        Spot::InsertRow(line) => Some(("addRow", line)),
        Spot::InsertColumn(line) => Some(("addColumn", line)),
        Spot::Column(column) => Some(("takeColumn", column)),
        Spot::Row(row) => Some(("takeRow", row)),
        Spot::Cell(..) => None,
    }
}

fn lines(table: &ResizeTarget) -> Value {
    let rows = table.rows.iter();
    json!({
        "cols": table.cols,
        "rows": rows.map(|row| json!([row.row, row.top, row.bottom])).collect::<Vec<_>>(),
        "rtl": table.rtl,
        "deep": table.table.0.len(),
    })
}

#[derive(Default)]
struct Found {
    tables: Vec<ResizeTarget>,
    grips: Vec<Value>,
}

impl Found {
    fn add(&mut self, area: Rect, (kind, line): (&str, usize), table: ResizeTarget) {
        let same = |held: &ResizeTarget| held.story == table.story && held.table == table.table;
        let index = self.tables.iter().position(same).unwrap_or_else(|| {
            self.tables.push(table);
            self.tables.len() - 1
        });
        let Rect { x, y, w, h } = area;
        self.grips.push(json!([x, y, w, h, kind, line, index]));
    }
}

impl Editor {
    pub(crate) fn tables(&mut self, params: &Value) -> Value {
        let page = params["page"].as_u64().unwrap_or_default() as usize;
        let layout = self.laid();
        let document = &self.session.doc;
        let mut found = Found::default();
        for (area, target) in borders(&layout, document, page, REACH) {
            found.add(area, edge(target.edge), target);
        }
        for held in spots(&layout, document, self.session.story(), page, REACH) {
            if let Some(kind) = spot(held.target.spot) {
                found.add(held.area, kind, held.target.geom);
            }
        }
        let tables: Vec<Value> = found.tables.iter().map(lines).collect();
        json!({ "value": { "tables": tables, "grips": found.grips } })
    }
}
