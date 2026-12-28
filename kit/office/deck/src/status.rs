use deckcraft_engine::Selection;
use deckcraft_engine::cmd::xfrm_of;
use deckcraft_engine::model::resolve::Ctx;
use deckcraft_engine::model::{Presentation, Shape, Slide};
use serde_json::{Value, json};

use crate::Editor;
use crate::scene::placed;

const SLOTS: [&str; 10] = [
    "bg1", "tx1", "bg2", "tx2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6",
];

fn told(document: &Presentation, selection: &Selection, shape: &Shape) -> Value {
    let mut told = serde_json::to_value(shape).unwrap_or_default();
    if let Some(kind) = told.get_mut("kind").and_then(Value::as_object_mut) {
        kind.remove("children");
        let rows = kind.get("rows").and_then(Value::as_array).map(Vec::len);
        if let Some(rows) = rows {
            kind.insert("rows".into(), json!(rows));
        }
    }
    json!({
        "is": shape.kind_name(),
        "place": placed(&xfrm_of(document, selection, shape)),
        "data": told,
    })
}

fn colours(document: &Presentation, slide: Option<&Slide>) -> Vec<String> {
    let Some(context) = slide.and_then(|slide| Ctx::for_slide(document, slide)) else {
        return Vec::new();
    };
    SLOTS
        .iter()
        .filter_map(|slot| {
            let wanted = json!({ "base": { "kind": "scheme", "slot": slot }, "mods": [] });
            let colour = context.color(&serde_json::from_value(wanted).ok()?, None);
            Some(format!("{:02X}{:02X}{:02X}", colour.r, colour.g, colour.b))
        })
        .collect()
}

impl Editor {
    fn asked(&mut self, id: &str) -> Value {
        self.session.execute(id, &json!({})).unwrap_or_default()
    }

    pub fn status(&mut self) -> Value {
        let format = self.asked("format.state");
        let text = self
            .state()
            .is_some_and(|state| state.selection.text.is_some());
        let ruler = if text {
            self.asked("format.ruler")
        } else {
            Value::Null
        };
        let Some(state) = self.state() else {
            return Value::Null;
        };
        let document = &state.doc;
        let slide = document.slides.get(state.selection.slide);
        let layout = slide.and_then(|slide| {
            document
                .masters
                .iter()
                .flat_map(|master| &master.layouts)
                .find(|layout| layout.id == slide.layout)
        });
        let first = state
            .selection
            .shapes
            .first()
            .and_then(|id| state.shape(*id));
        json!({
            "format": format,
            "ruler": ruler,
            "colours": colours(document, slide.map(AsRef::as_ref)),
            "layout": layout.map(|layout| layout.name.clone()),
            "transition": slide.and_then(|slide| slide.transition.as_ref()).map(|transition| json!({
                "kind": transition.kind,
                "option": transition.option,
                "duration": transition.duration_ms,
                "onClick": transition.advance_on_click,
                "after": transition.advance_after_ms,
                "sound": transition.sound.is_some(),
            })),
            "hidden": slide.is_some_and(|slide| slide.hidden),
            "background": slide.is_some_and(|slide| slide.background.is_some()),
            "graphics": slide.is_none_or(|slide| slide.show_master_shapes),
            "notes": slide.map(|slide| slide.notes_text()),
            "show": document.show,
            "footer": document.header_footer,
            "shape": first.map(|shape| told(document, &state.selection, shape)),
            "diagram": self.standing().map(|(group, point)| {
                let mut told = json!(group.diagram);
                told["id"] = json!(group.id.0);
                told["point"] = json!(point);
                told["place"] = placed(&xfrm_of(document, &state.selection, group));
                told
            }),
            "count": state.selection.shapes.len(),
        })
    }
}
