use deckcraft_engine::cmd::text::caret_line;
use deckcraft_engine::cmd::xfrm_of;
use deckcraft_engine::geom::Rect;
use deckcraft_engine::model::ShapeId;
use deckcraft_engine::{DocState, Target, TextSel};
use office_bridge::read;
use serde_json::{Value, json};

use crate::Editor;
use crate::scene::spot;
use crate::view::{corners, marked};

pub const PLACES: &str = "surface.places";
const MOST: usize = 8;

fn own(state: &DocState) -> Value {
    let selection = &state.selection;
    if selection.target != Target::Slides {
        return Value::Null;
    }
    let shapes: Vec<_> = selection.shapes.iter().take(MOST).collect();
    json!([selection.slide, shapes, selection.text])
}

fn placed(state: &DocState, other: &Value) -> Option<Value> {
    let slide: usize = read(&other[0]).ok()?;
    state.doc.slides.get(slide)?;
    if state.selection.target != Target::Slides || state.selection.slide != slide {
        return Some(json!({ "slide": slide, "frames": [], "caret": null, "marked": [] }));
    }
    let shapes: Vec<ShapeId> = read(&other[1]).ok()?;
    let shapes = shapes.iter().take(MOST).filter_map(|id| state.shape(*id));
    let frames: Vec<Value> = shapes
        .map(|shape| {
            let place = xfrm_of(&state.doc, &state.selection, shape);
            corners(Rect::new(0.0, 0.0, place.w, place.h), place.affine())
        })
        .collect();
    let text: Option<TextSel> = read(&other[2]).ok()?;
    let text = text.filter(|text| !text.notes);
    let line = text.as_ref().and_then(|text| caret_line(state, text));
    Some(json!({
        "slide": slide,
        "frames": frames,
        "caret": line.map(|(top, bottom)| [spot(top), spot(bottom)]),
        "marked": text.map(|text| marked(state, &text)).unwrap_or_default(),
    }))
}

impl Editor {
    pub(crate) fn places(&self, params: &Value) -> Result<Value, String> {
        let state = self.state().ok_or("no file is open")?;
        let others = params["others"].as_array().into_iter().flatten();
        let others: Vec<Value> = others
            .map(|other| placed(state, other).unwrap_or_default())
            .collect();
        Ok(json!({ "own": own(state), "others": others }))
    }
}
