use std::sync::Arc;

use deckcraft_engine::media_refs::presentation_media;
use deckcraft_engine::model::style::PictureFill;
use deckcraft_engine::model::{Shape, ShapeId, ShapeKind};
use serde_json::Value;

use crate::Editor;

pub const COMPRESS: &str = "picture.compress";

fn pictures(shapes: &mut [Shape], apply: &mut dyn FnMut(ShapeId, &mut PictureFill)) {
    for shape in shapes {
        if let ShapeKind::Picture { fill } = &mut shape.kind {
            apply(shape.id, fill);
        }
        if let Some(inner) = shape.children_mut() {
            pictures(inner, apply);
        }
    }
}

impl Editor {
    pub(crate) fn cut_for_good(&mut self, params: &Value) -> Result<usize, String> {
        if params["deleteCropped"] == false {
            return Ok(0);
        }
        let is_all = params["all"] == true;
        let done = self.session.edit(|document, selection| {
            let (mut originals, mut left) = (Vec::new(), 0);
            for (at, slide) in document.slides.iter_mut().enumerate() {
                if !is_all && at != selection.slide {
                    continue;
                }
                let shapes = &mut Arc::make_mut(slide).shapes;
                pictures(shapes, &mut |id, fill| {
                    if is_all || selection.shapes.contains(&id) {
                        originals.extend(fill.artistic.take().map(|look| look.original));
                        left += usize::from(fill.crop.iter().any(|side| *side > 0.0));
                    }
                });
            }
            let used = presentation_media(document);
            let media = &mut document.media;
            media.retain(|one| !originals.contains(&one.id) || used.contains(&one.id));
            Ok(left)
        });
        done.map_err(|error| error.to_string())
    }
}
