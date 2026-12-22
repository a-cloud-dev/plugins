use crate::EditorError;
use crate::presentation::PresentationEditor;
use deckcraft_engine::DocState;
use deckcraft_engine::cmd::xfrm_of;
use deckcraft_engine::model::{Presentation, Shape};
use serde_json::{Value, json};

fn shape_json(doc: &Presentation, state: &DocState, shape: &Shape) -> Value {
    let at = xfrm_of(doc, &state.selection, shape);
    json!({
        "id": shape.id, "name": shape.name,
        "x": at.x, "y": at.y, "w": at.w, "h": at.h, "rot": at.rot,
        "text": shape.text.as_ref().map(|t| t.text()).unwrap_or_default(),
        "placeholder": shape.ph.is_some(), "hidden": shape.hidden, "locked": shape.locked,
    })
}

fn slides_json(doc: &Presentation) -> Vec<Value> {
    doc.slides
        .iter()
        .map(|s| json!({"id": s.id, "name": s.name, "hidden": s.hidden}))
        .collect()
}

fn pages_json(doc: &Presentation) -> Vec<Value> {
    (1..=doc.slides.len())
        .map(|number| json!({"w": doc.slide_size.width, "h": doc.slide_size.height, "number": number}))
        .collect()
}

impl PresentationEditor {
    pub(crate) fn slides_view(&mut self, query: &Value) -> Result<Value, EditorError> {
        let state = self
            .session
            .active()
            .ok_or_else(|| EditorError::Query("no presentation".into()))?;
        let doc = &state.doc;
        let current = query
            .get("slide")
            .and_then(Value::as_u64)
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(state.selection.slide);
        let slide = doc.slides.get(current);
        if slide.is_none() && !doc.slides.is_empty() {
            return Err(EditorError::Query(format!("no slide {current}")));
        }
        let shapes: Vec<Value> = slide
            .into_iter()
            .flat_map(|s| s.shapes.iter())
            .map(|s| shape_json(doc, state, s))
            .collect();
        let selected: Vec<Value> = state.selection.shapes.iter().map(|id| json!(id)).collect();
        let boxes: Vec<Value> = shapes
            .iter()
            .filter(|s| selected.contains(&s["id"]))
            .map(|s| json!({"page": current, "x": s["x"], "y": s["y"], "w": s["w"], "h": s["h"]}))
            .collect();
        Ok(json!({
            "revision": self.revision,
            "pages": pages_json(doc),
            "slides": slides_json(doc),
            "current": current,
            "slideSize": {"w": doc.slide_size.width, "h": doc.slide_size.height},
            "shapes": shapes,
            "selected": selected,
            "selection": boxes,
            "selectedSlides": state.selection.slides.iter().map(|id| json!(id)).collect::<Vec<_>>(),
            "caret": null,
            "notes": slide.map_or_else(String::new, |s| s.notes.text()),
            "layoutMs": 0,
        }))
    }
}
