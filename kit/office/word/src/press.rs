use serde_json::{Value, json};
use wordcraft_engine::cmd::objects::picked_objects;
use wordcraft_engine::doc::{PartKind, StoryRef};
use wordcraft_engine::layout::Placed;

use crate::Editor;

pub const PRESS: &str = "surface.press";
const NEAR: f32 = 3.0;

#[derive(Clone, Copy)]
struct Spot {
    page: usize,
    x: f32,
    y: f32,
}

impl Spot {
    fn json(self, extend: bool) -> Value {
        json!({ "page": self.page, "x": self.x, "y": self.y, "extend": extend })
    }
}

impl Editor {
    pub(crate) fn press(&mut self, params: &Value) -> Result<Value, String> {
        let number = |key: &str| params[key].as_f64().unwrap_or_default() as f32;
        let flag = |key: &str| params[key].as_bool().unwrap_or_default();
        let at = Spot {
            page: params["page"].as_u64().unwrap_or_default() as usize,
            x: number("x"),
            y: number("y"),
        };
        let extend = flag("extend");
        if self.press_object(at, extend)? {
            return Ok(json!({ "value": { "text": false }, "requests": [] }));
        }
        let count = params["count"].as_u64().unwrap_or(1);
        if count == 2 && self.press_header(at, flag("locked"))? {
            return Ok(json!({ "value": { "text": false }, "requests": [] }));
        }
        self.place(at, extend)?;
        let margin = self.laid().selection_bar_at(at.page, at.x, at.y);
        let wider = match (count, margin) {
            (1, None) => None,
            (1, Some(_)) => Some("select.line"),
            (2, None) => Some("select.word"),
            _ => Some("select.paragraph"),
        };
        if let Some(id) = wider {
            self.run(id, &json!({}))?;
        }
        Ok(json!({ "value": { "text": true }, "requests": [] }))
    }

    fn is_note(&self, story: StoryRef) -> bool {
        let StoryRef::Part(id) = story else {
            return false;
        };
        let part = self.session.doc.parts.get(&id);
        part.is_some_and(|part| matches!(part.kind, PartKind::Footnote | PartKind::Endnote))
    }

    fn note_at(&mut self, at: Spot) -> Option<StoryRef> {
        let layout = self.laid();
        let lines = layout.pages.get(at.page)?.items.iter();
        let starts = lines.filter_map(|item| match item {
            Placed::Lines { story, y, .. } if *y <= at.y => Some((*y, *story)),
            _ => None,
        });
        let nearest = starts.max_by(|one, other| one.0.total_cmp(&other.0))?.1;
        self.is_note(nearest).then_some(nearest)
    }

    fn place(&mut self, at: Spot, extend: bool) -> Result<(), String> {
        let now = self.session.story();
        let inside = self.is_note(now);
        let wanted = match self.note_at(at) {
            Some(note) if now == StoryRef::Body || inside => note,
            None if inside => StoryRef::Body,
            _ => now,
        };
        let found = (wanted != now && !extend)
            .then(|| self.laid().hit(at.page, at.x, at.y, wanted))
            .flatten();
        let params = match found {
            Some(pos) => json!({ "pos": pos }),
            None => at.json(extend),
        };
        self.run("caret.set", &params).map(drop)
    }

    fn press_object(&mut self, at: Spot, extend: bool) -> Result<bool, String> {
        if extend && picked_objects(&self.session).is_empty() {
            return Ok(false);
        }
        let layout = self.laid();
        let Some(hit) = layout.object_at(at.page, at.x, at.y, NEAR) else {
            return Ok(false);
        };
        let anchor = json!(hit.pos());
        if extend {
            self.run("select.addObject", &json!({ "pos": anchor }))?;
            return Ok(true);
        }
        let mut focus = anchor.clone();
        focus["off"] = json!(anchor["off"].as_u64().unwrap_or_default() + 3);
        self.run("select.range", &json!({ "anchor": anchor, "focus": focus }))?;
        Ok(true)
    }

    fn press_header(&mut self, at: Spot, locked: bool) -> Result<bool, String> {
        let layout = self.laid();
        let header = layout.header_footer_at(at.page, at.y).map(|(_, top)| top);
        let body = self.session.story() == StoryRef::Body;
        let id = match (body, header) {
            (true, Some(true)) if !locked => "insert.editHeader",
            (true, Some(false)) if !locked => "insert.editFooter",
            (false, None) => "insert.closeHeader",
            _ => return Ok(false),
        };
        self.run(id, &json!({ "page": at.page }))?;
        Ok(body)
    }
}
