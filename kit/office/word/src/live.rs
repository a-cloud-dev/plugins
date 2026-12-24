use office_bridge::fits;
use office_bridge::read;
use office_bridge::together::{Held, asked};
use serde_json::{Value, json};
use wordcraft_engine::Selection;
use wordcraft_engine::Session;
use wordcraft_engine::doc::{Document, Pos};
use wordcraft_engine::io::open_bytes_with;

use crate::Editor;
use crate::together::{Word, moved_place};

pub const PLACES: &str = "surface.places";

struct Alone<'a>(&'a mut Session);

impl Held<Word> for Alone<'_> {
    fn document(&self) -> Document {
        self.0.doc.clone()
    }

    fn put(&mut self, document: Document, sides: [&Document; 3]) {
        let session = &mut *self.0;
        session.close_typing();
        session.sel = Selection {
            anchor: moved_place(sides, &document, &session.sel.anchor),
            focus: moved_place(sides, &document, &session.sel.focus),
        };
        session.doc = document;
        session.touch();
    }

    fn steps(&self) -> u64 {
        self.0.undo_mark()
    }

    fn undo(&mut self) -> bool {
        !self.0.step_lifts_protection(false) && self.0.undo()
    }

    fn redo(&mut self) -> bool {
        !self.0.step_lifts_protection(true) && self.0.redo()
    }
}

fn spot(place: &Pos) -> Value {
    json!([place.story, place.path, place.off])
}

fn place(value: &Value) -> Option<Pos> {
    Some(Pos::new(
        read(&value[0]).ok()?,
        read(&value[1]).ok()?,
        read(&value[2]).ok()?,
    ))
}

impl Editor {
    pub(crate) fn shared(&mut self, id: &str, params: &Value) -> Option<Result<Value, String>> {
        asked(&mut self.room, &mut Alone(&mut self.session), id, params)
    }

    pub(crate) fn wrote(&mut self) {
        if let Some(room) = &mut self.room {
            room.wrote();
        }
    }

    pub fn agreed(&mut self, name: &str, sent: bool) -> Result<Vec<u8>, String> {
        let room = self.room.as_mut().ok_or("no room is open")?;
        let document = room.hold(sent);
        self.save_of(&document, name)
    }

    pub fn renew(&mut self, name: &str, bytes: &[u8], alone: bool) -> Result<(), String> {
        fits(bytes)?;
        let password = self.lock.as_ref().map(|(_, password)| password.as_str());
        let (document, _) = open_bytes_with(name, bytes, password)?;
        let room = self.room.as_mut().ok_or("no room is open")?;
        room.renew(&mut Alone(&mut self.session), document, alone)
    }

    pub(crate) fn places(&mut self, params: &Value) -> Value {
        let layout = self.session.layout();
        let document = &self.session.doc;
        let hint = self.session.page_hint;
        let others = params["others"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        let found: Vec<Value> = others
            .iter()
            .map(|other| {
                let (Some(anchor), Some(focus)) = (place(&other[0]), place(&other[1])) else {
                    return Value::Null;
                };
                let (anchor, focus) = (document.clamp(&anchor), document.clamp(&focus));
                let caret = layout
                    .caret_on(&focus, hint)
                    .map(|caret| json!([caret.page, caret.x, caret.top, caret.height]));
                let marked: Vec<Value> = layout
                    .selection_rects(document, &anchor, &focus, hint)
                    .into_iter()
                    .filter(|_| anchor != focus)
                    .map(|(page, area)| json!([page, area.x, area.y, area.w, area.h]))
                    .collect();
                json!({ "caret": caret, "marked": marked })
            })
            .collect();
        let own = &self.session.sel;
        json!({ "value": { "others": found, "own": [spot(&own.anchor), spot(&own.focus)] } })
    }
}
