use office_bridge::read;
use office_bridge::together::{Held, asked};
use office_bridge::{Lock, fits};
use serde_json::{Value, json};
use wordcraft_engine::Selection;
use wordcraft_engine::Session;
use wordcraft_engine::doc::{Document, Pos};
use wordcraft_engine::io::open_bytes_with;

use crate::Editor;
use crate::together::{Word, moved_place};

pub const PLACES: &str = "surface.places";

struct Alone<'a> {
    session: &'a mut Session,
    since: Option<&'a Document>,
}

impl Held<Word> for Alone<'_> {
    fn document(&self) -> Document {
        self.session.doc.clone()
    }

    fn put(&mut self, document: Document, sides: [&Document; 3]) {
        let session = &mut *self.session;
        session.sel = Selection {
            anchor: moved_place(sides, &document, &session.sel.anchor),
            focus: moved_place(sides, &document, &session.sel.focus),
        };
        session.doc = document;
        session.touch();
    }

    fn steps(&self) -> u64 {
        self.session.undo_mark()
    }

    fn undo(&mut self) -> bool {
        !self.session.step_lifts_protection(false) && self.session.undo()
    }

    fn redo(&mut self) -> bool {
        !self.session.step_lifts_protection(true) && self.session.redo()
    }

    fn typing_since(&self) -> Option<Document> {
        self.since.filter(|_| self.session.typing_open()).cloned()
    }

    fn rest(&mut self) {
        self.session.close_typing();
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
        let mut alone = Alone {
            session: &mut self.session,
            since: self.since.as_ref(),
        };
        asked(&mut self.room, &mut alone, id, params)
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
        let (bytes, lock) = Lock::of(bytes, self.lock.as_ref().map(Lock::password))?;
        self.lock = lock;
        let bytes = &*bytes;
        let password = self.lock.as_ref().map(Lock::password);
        let (document, _) = open_bytes_with(name, bytes, password)?;
        let room = self.room.as_mut().ok_or("no room is open")?;
        let mut held = Alone {
            session: &mut self.session,
            since: self.since.as_ref(),
        };
        room.renew(&mut held, document, alone)
    }

    pub(crate) fn places(&mut self, params: &Value) -> Value {
        let layout = self.laid();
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
