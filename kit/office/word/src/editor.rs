use std::sync::Arc;

use office_bridge::{MAX_SIDE, fits, reserved};
use serde_json::{Value, json};
use wordcraft_engine::Session;
use wordcraft_engine::layout::DocLayout;
use wordcraft_engine::render::{RenderOptions, render_area_to};
use wordcraft_geom::Rect;

use crate::changed::{Changed, changes};
use crate::press::PRESS;

const ASKED: &[&str] = &["view.state"];
const LOCAL: &[&str] = &["text.", "format.", "para.", "caret.", "select.", "list."];

fn shows(id: &str) -> bool {
    id.starts_with("view.") && !ASKED.contains(&id)
}

pub struct Editor {
    pub(crate) session: Session,
    pub(crate) shown: Arc<DocLayout>,
    pub(crate) repaint: bool,
}

impl Editor {
    pub fn open(name: &str, bytes: &[u8], password: Option<&str>) -> Result<Self, String> {
        fits(bytes)?;
        let (document, _) = wordcraft_engine::io::open_bytes_with(name, bytes, password)?;
        Ok(Self {
            session: Session::new(document),
            shown: Arc::default(),
            repaint: true,
        })
    }

    pub fn run(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        if id == PRESS {
            return self.press(params);
        }
        if reserved(id) {
            return Err(format!("{id} is not available here"));
        }
        let before = self.session.rev();
        let result = self
            .session
            .run(id, params)
            .map_err(|error| error.to_string())?;
        let moved = LOCAL.iter().any(|prefix| id.starts_with(prefix));
        if !moved && (self.session.rev() != before || shows(id)) {
            self.repaint = true;
        }
        Ok(json!({
            "value": result,
            "requests": std::mem::take(&mut self.session.ui_requests),
        }))
    }

    pub(crate) fn refresh(&mut self) -> (Arc<DocLayout>, Changed) {
        let layout = self.session.layout();
        let changed = if std::mem::take(&mut self.repaint) {
            Changed::Everything
        } else {
            changes(&self.shown, &layout)
        };
        self.shown = layout.clone();
        (layout, changed)
    }

    pub fn commands(&self) -> Value {
        self.session
            .registry
            .all()
            .iter()
            .filter(|command| !reserved(command.id))
            .map(|command| {
                json!({
                    "id": command.id,
                    "label": command.label,
                    "location": command.location,
                    "shortcut": command.shortcut,
                    "changes": command.mutates,
                })
            })
            .collect()
    }

    pub fn disabled(&self) -> Value {
        self.session
            .registry
            .all()
            .iter()
            .filter(|command| !reserved(command.id))
            .filter_map(|command| (command.enabled)(&self.session).map(|_| command.id))
            .collect()
    }

    pub fn copied(&mut self) -> Value {
        if self.session.run("edit.copy", &json!({})).is_err() {
            return Value::Null;
        }
        json!({ "text": self.session.clipboard_text, "html": self.session.clipboard_html })
    }

    pub fn paint(
        &mut self,
        page: usize,
        area: [f32; 4],
        size: [u32; 2],
        dark: bool,
    ) -> Option<Vec<u8>> {
        let layout = self.session.layout();
        let page = layout.pages.get(page)?;
        let [x, y, w, h] = area;
        let [width, height] = size.map(|side| side.clamp(1, MAX_SIDE));
        let options = self.options(dark);
        let area = Rect::new(x, y, w, h);
        if dark {
            return Some(crate::dark::render(
                &self.session.doc,
                page,
                area,
                [width, height],
                &options,
            ));
        }
        let drawn = render_area_to(&self.session.doc, page, area, width, height, &options);
        Some(drawn.to_straight())
    }

    fn options(&self, dark: bool) -> RenderOptions {
        let mut options = RenderOptions {
            baseline_snap: true,
            dark,
            ..RenderOptions::default()
        };
        let view = &self.session.view;
        options.display.marks = view.marks;
        options.display.always = self.session.prefs.marks;
        options.display.placeholders = true;
        options.display.markup = view.show_markup;
        options.display.hide_ink = view.hide_ink;
        options.display.revisions = self.session.prefs.markup.clone();
        options
    }

    pub fn save(&self, name: &str) -> Result<Vec<u8>, String> {
        wordcraft_engine::io::save_bytes(name, &self.session.doc)
    }
}
