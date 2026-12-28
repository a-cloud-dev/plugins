use serde_json::{Value, json};
use wordcraft_engine::CmdError;
use wordcraft_engine::cmd::table_mouse::{Spot, spots, target_at};
use wordcraft_engine::cmd::table_resize::{Edge, REACH, ResizeTarget, borders, resize_target};
use wordcraft_engine::doc::Document;
use wordcraft_engine::layout::{DocLayout, ViewMode};
use wordcraft_geom::Rect;

use crate::Editor;

pub const GRASPS: [&str; 4] = [
    "table.resizeDrag",
    "table.fitColumn",
    "table.selectAt",
    "table.insertAt",
];
const GONE: &str = "there's no table border there";

struct Grasp {
    table: ResizeTarget,
    spot: Option<Spot>,
}

struct Place {
    page: usize,
    x: f32,
    y: f32,
    table: ResizeTarget,
}

fn middle(area: Rect) -> (f32, f32) {
    (area.x + area.w / 2.0, area.y + area.h / 2.0)
}

fn number(params: &Value, key: &str) -> Option<f32> {
    params[key].as_f64().map(|number| number as f32)
}

impl Grasp {
    fn is(&self, other: &ResizeTarget) -> bool {
        self.table.story == other.story && self.table.table == other.table
    }

    fn on(&self, layout: &DocLayout, document: &Document, page: usize) -> Option<Place> {
        let place = |x, y, table| Place { page, x, y, table };
        if let Some(spot) = self.spot {
            let mut all = spots(layout, document, self.table.story, page, REACH).into_iter();
            let found = all.find(|held| held.target.spot == spot && self.is(&held.target.geom))?;
            let (x, y) = middle(found.area);
            return Some(place(x, y, found.target.geom));
        }
        let mut all = borders(layout, document, page, REACH).into_iter();
        let (area, table) = all.find(|(_, held)| held.edge == self.table.edge && self.is(held))?;
        let (x, y) = middle(area);
        Some(match table.edge {
            Edge::Column(line) => place(table.cols.get(line).copied().unwrap_or(x), y, table),
            _ => place(x, y, table),
        })
    }
}

fn moved(params: &Value, shown: &ResizeTarget, place: &Place) -> Value {
    let wide = |table: &ResizeTarget| (table.right() - table.left()).max(1.0);
    let share = wide(&place.table) / wide(shown);
    let mut own = params.clone();
    own["page"] = json!(place.page);
    for (from, to, at, share) in [("x", "toX", place.x, share), ("y", "toY", place.y, 1.0)] {
        own[from] = json!(at);
        if let Some((start, end)) = number(params, from).zip(number(params, to)) {
            own[to] = json!(at + (end - start) * share);
        }
    }
    own
}

impl Editor {
    fn grasped(&mut self, params: &Value) -> Option<Grasp> {
        let page = params["page"].as_u64()? as usize;
        let (x, y) = (number(params, "x")?, number(params, "y")?);
        let layout = self.laid();
        let document = &self.session.doc;
        if let Some(table) = resize_target(&layout, document, page, x, y, REACH) {
            return Some(Grasp { table, spot: None });
        }
        let story = self.session.story();
        let target = target_at(&layout, document, story, page, x, y, REACH)?;
        Some(Grasp {
            table: target.geom,
            spot: Some(target.spot),
        })
    }

    pub(crate) fn on_paper(&mut self, id: &str, params: &Value) -> Result<Value, CmdError> {
        let gone = || CmdError::Failed(GONE.into());
        let grasp = self.grasped(params).ok_or_else(gone)?;
        let shown = std::mem::replace(&mut self.session.view.mode, ViewMode::Print);
        let layout = self.session.layout();
        let document = &self.session.doc;
        let place = (0..layout.pages.len()).find_map(|page| grasp.on(&layout, document, page));
        let result = place
            .ok_or_else(gone)
            .and_then(|place| self.session.run(id, &moved(params, &grasp.table, &place)));
        self.session.view.mode = shown;
        result
    }
}
