use deckcraft_engine::cmd::xfrm_of;
use deckcraft_engine::model::ShapeKind;
use serde_json::{Value, json};

use crate::Editor;
use crate::scene::placed;

impl Editor {
    pub fn clips(&self, slide: usize) -> Value {
        let Some(state) = self.state() else {
            return Value::Null;
        };
        let shapes = state.doc.slides.get(slide).map(|slide| &slide.shapes);
        shapes
            .into_iter()
            .flatten()
            .filter_map(|shape| {
                let ShapeKind::Media(clip) = &shape.kind else {
                    return None;
                };
                let held = state.doc.media(clip.media)?;
                let mut selection = state.selection.clone();
                selection.slide = slide;
                Some(json!({
                    "id": shape.id,
                    "place": placed(&xfrm_of(&state.doc, &selection, shape)),
                    "type": held.content_type,
                    "held": !held.data.is_empty(),
                    "clip": clip,
                }))
            })
            .collect()
    }

    pub fn clip(&self, id: u32) -> Option<Vec<u8>> {
        let state = self.state()?;
        let clip = state
            .doc
            .slides
            .iter()
            .flat_map(|slide| &slide.shapes)
            .find_map(|shape| match &shape.kind {
                ShapeKind::Media(clip) if shape.id.0 == id => Some(clip),
                _ => None,
            })?;
        Some(state.doc.media(clip.media)?.data.to_vec())
    }
}
