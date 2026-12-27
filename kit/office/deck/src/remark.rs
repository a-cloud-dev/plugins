use deckcraft_engine::cmd::xfrm_of;
use deckcraft_engine::geom::Rect;
use deckcraft_engine::model::{Presentation, Shape, ShapeId, SlideId};
use deckcraft_engine::{DocState, Target};
use serde_json::{Value, json};

use crate::Editor;
use crate::view::corners;

pub const HOLD: &str = "surface.hold";
pub const HELD: &str = "surface.held";
pub const REMARK: &str = "surface.remark";

const GONE: &str = "what is commented on is gone";

#[derive(Clone, Copy)]
pub struct Kept {
    slide: SlideId,
    shape: Option<ShapeId>,
}

impl Kept {
    pub fn renamed(
        self,
        was: &Presentation,
        from: &Presentation,
        name: impl Fn(&mut ShapeId),
    ) -> Self {
        let slide = was
            .slide_index(self.slide)
            .and_then(|at| from.slides.get(at));
        let mut shape = self.shape;
        shape.iter_mut().for_each(name);
        Self {
            slide: slide.map_or(self.slide, |slide| slide.id),
            shape,
        }
    }

    fn found(self, state: &DocState) -> Option<(usize, Option<&Shape>)> {
        let at = state.doc.slide_index(self.slide)?;
        let shape = self.shape.map(|id| state.doc.slides[at].shape(id));
        match shape {
            Some(None) => None,
            shape => Some((at, shape.flatten())),
        }
    }
}

impl Editor {
    pub(crate) fn hold(&mut self) -> Result<Value, String> {
        let state = self.state().ok_or("no file is open")?;
        let selection = &state.selection;
        let slide = state
            .doc
            .slides
            .get(selection.slide)
            .ok_or("there is no slide")?;
        let written = selection.text.as_ref().filter(|text| !text.notes);
        let shape = selection.shapes.first().copied();
        self.remark = Some(Kept {
            slide: slide.id,
            shape: shape.or_else(|| written.map(|text| text.shape)),
        });
        self.held()
    }

    pub(crate) fn held(&self) -> Result<Value, String> {
        let state = self.state().ok_or("no file is open")?;
        let Some(kept) = self.remark else {
            return Ok(Value::Null);
        };
        let Some((slide, shape)) = kept.found(state) else {
            return Ok(json!({ "gone": true, "slide": null, "frames": [] }));
        };
        let selection = &state.selection;
        let is_shown = selection.target == Target::Slides && selection.slide == slide;
        let frames: Vec<Value> = shape
            .filter(|_| is_shown)
            .map(|shape| {
                let place = xfrm_of(&state.doc, selection, shape);
                corners(Rect::new(0.0, 0.0, place.w, place.h), place.affine())
            })
            .into_iter()
            .collect();
        Ok(json!({ "gone": false, "slide": slide, "frames": frames }))
    }

    pub(crate) fn remark(&mut self, params: &Value) -> Result<Value, String> {
        let kept = self.remark.ok_or(GONE)?;
        let state = self.state().ok_or("no file is open")?;
        let (slide, shape) = kept.found(state).ok_or(GONE)?;
        let shape = shape.map(|shape| shape.id);
        if state.selection.target != Target::Slides {
            self.run_alone("view.closeMaster", &json!({}))?;
        }
        self.run_alone("slide.go", &json!({ "index": slide }))?;
        let state = self.state().ok_or("no file is open")?;
        let place = shape
            .and_then(|id| state.shape(id))
            .map(|shape| xfrm_of(&state.doc, &state.selection, shape));
        let mut given = json!({ "text": params["text"] });
        if let Some(place) = place {
            given["id"] = json!(shape);
            given["x"] = json!(place.x + place.w);
            given["y"] = json!(place.y);
        }
        let answer = self.run_alone("comment.add", &given)?;
        if let Some(id) = shape {
            self.run_alone("edit.select", &json!({ "ids": [id] }))?;
        }
        self.remark = None;
        Ok(answer["value"].clone())
    }
}
