use std::sync::Arc;

use office_bridge::together::Room;
use office_bridge::{Lock, MAX_SIDE, Speller, Theme, fits, losses, reserved};
use serde_json::{Value, json};
use wordcraft_engine::Session;
use wordcraft_engine::cmd::table::split_targets;
use wordcraft_engine::doc::Document;
use wordcraft_engine::io::{ExportOptions, open_bytes_with, save_bytes_with};
use wordcraft_engine::layout::DocLayout;
use wordcraft_engine::render::{RenderOptions, render_area_to};
use wordcraft_geom::Rect;

use crate::aloud::SENTENCES;
use crate::cells::CELLS;
use crate::changed::{Changed, changes};
use crate::compress::COMPRESS;
use crate::cover::COVER;
use crate::crop::PICTURE;
use crate::edges::whole;
use crate::flow::FLOW;
use crate::framed::framed_in;
use crate::guard::GUARD;
use crate::incoming::incoming;
use crate::link::FOLLOW;
use crate::live::PLACES;
use crate::markdown::with_pictures;
use crate::narrow::{BOUNDS, Narrow};
use crate::originals::{kept, needed, recalled};
use crate::paper::GRASPS;
use crate::press::PRESS;
use crate::proof::{MEND, TEXTS};
use crate::quotes::INSERT;
use crate::remark::{HELD, HOLD, Kept, REMARK};
use crate::spelling::OWN;
use crate::styles::STYLES;
use crate::tables::TABLES;
use crate::together::Word;

const ASKED: &[&str] = &["view.state"];
const LOCAL: &[&str] = &["text.", "format.", "para.", "caret.", "select.", "list."];

fn shows(id: &str) -> bool {
    id.starts_with("view.") && !ASKED.contains(&id)
}

fn ending(name: &str) -> String {
    name.rsplit('.').next().unwrap_or_default().to_lowercase()
}

const OPEN_TEXT: [&str; 2] = ["odt", "ott"];
const FEWEST_MERGED: usize = 2;
const STEPS_OF_TYPING: &[&str] = &[INSERT, "equation.type"];

pub struct Editor {
    pub(crate) session: Session,
    pub(crate) shown: Arc<DocLayout>,
    pub(crate) repaint: bool,
    theme: Option<Theme>,
    pub(crate) paged: bool,
    pub(crate) lock: Option<Lock>,
    pub(crate) room: Option<Room<Word>>,
    pub(crate) speller: Speller,
    pub(crate) typing: bool,
    pub(crate) since: Option<Document>,
    pub(crate) narrow: Narrow,
    pub(crate) remark: Option<Kept>,
}

impl Editor {
    pub fn open(name: &str, bytes: &[u8], password: Option<&str>) -> Result<Self, String> {
        fits(bytes)?;
        let (bytes, lock) = Lock::of(bytes, password)?;
        let bytes = &*bytes;
        let incoming = incoming(bytes);
        let read = incoming.as_ref().map_or(bytes, |held| &held.bytes);
        let framed = framed_in(read);
        let read = framed.as_ref().map_or(read, |held| &held.bytes);
        let (mut document, locked) = open_bytes_with(name, read, password)?;
        if let Some(framed) = framed {
            framed.put_back(&mut document);
        }
        if let Some(incoming) = incoming {
            incoming.put_back(&mut document);
        }
        let password = password.filter(|_| locked);
        Ok(Self {
            session: Session::new(document),
            shown: Arc::default(),
            repaint: true,
            theme: Theme::of(bytes),
            paged: false,
            lock: lock.or_else(|| password.map(Lock::with)),
            room: None,
            speller: Speller::default(),
            typing: false,
            since: None,
            narrow: Narrow::default(),
            remark: None,
        })
    }

    pub fn run(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        if let Some(answer) = self.shared(id, params) {
            return answer.map(|value| json!({ "value": value }));
        }
        let before = self.session.rev();
        let focus = self.session.sel.focus.clone();
        if STEPS_OF_TYPING.contains(&id) && !self.session.typing_open() {
            self.since = Some(self.session.doc.clone());
        }
        let answer = self.run_alone(id, params);
        if self.session.rev() != before {
            self.wrote();
        }
        self.typed(id, before, &focus);
        answer
    }

    fn of_surface(&mut self, id: &str, params: &Value) -> Option<Result<Value, String>> {
        Some(match id {
            PLACES => Ok(self.places(params)),
            PRESS => self.press(params),
            FLOW => Ok(self.flow(params)),
            SENTENCES => Ok(self.sentences()),
            TEXTS => Ok(self.texts()),
            MEND => self.mend(params),
            STYLES => Ok(self.styles()),
            FOLLOW => self.follow(),
            PICTURE => Ok(self.picture()),
            CELLS => self.delete_cells(params),
            COVER => self.cover(params),
            COMPRESS => self.compress(params),
            TABLES => Ok(self.tables(params)),
            GUARD => Ok(self.guard()),
            HOLD => Ok(self.hold()),
            HELD => Ok(self.held()),
            REMARK => self.remark(params),
            _ => return None,
        })
    }

    pub(crate) fn run_alone(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        if let Some(answer) = self.of_surface(id, params) {
            return answer;
        }
        if let Some(answer) = self.proofed(id, params) {
            return Ok(answer);
        }
        if OWN.contains(&id)
            && let Some(answer) = self.spelled(id, params)
        {
            return answer.map(|value| json!({ "value": value, "requests": [] }));
        }
        if reserved(id) {
            return Err(format!("{id} is not available here"));
        }
        self.lend(id);
        recalled(&mut self.session, id);
        let quoted = (id == INSERT).then(|| self.quoted(params)).flatten();
        let before = self.session.rev();
        let capitals = self.session.prefs.autocorrect.cap_sentences;
        if id == INSERT && self.after_an_address(params) {
            self.session.prefs.autocorrect.cap_sentences = false;
        }
        let own = self.before_words(id, params);
        let own = own.or_else(|| (id == BOUNDS).then(|| self.unshrunk(params)).flatten());
        let given = quoted.as_ref().or(own.as_ref()).unwrap_or(params);
        let mark = self.session.undo_mark();
        let result = if self.flows() && GRASPS.contains(&id) {
            self.on_paper(id, params)
        } else {
            self.session.run(id, given)
        };
        kept(&mut self.session, id);
        self.after_words(id, params, result.as_ref().ok(), mark);
        if id == INSERT {
            self.session.prefs.autocorrect.cap_sentences = capitals;
        }
        let result = result.map_err(|error| error.to_string())?;
        let moved = LOCAL.iter().any(|prefix| id.starts_with(prefix));
        if !moved && (self.session.rev() != before || shows(id)) {
            self.repaint = true;
        }
        Ok(json!({
            "value": result,
            "requests": std::mem::take(&mut self.session.ui_requests),
        }))
    }

    pub(crate) fn theme(&self) -> Option<&Theme> {
        self.theme.as_ref()
    }

    pub(crate) fn refresh(&mut self) -> (Arc<DocLayout>, Changed) {
        let layout = self.laid();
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
            .chain((split_targets(&self.session).len() < FEWEST_MERGED).then_some("table.merge"))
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
        let [x, y, w, h] = area;
        let [width, height] = size.map(|side| side.clamp(1, MAX_SIDE));
        let options = self.options(dark);
        let area = Rect::new(x, y, w, h);
        self.narrowly(|session, layout| {
            let page = layout.pages.get(page)?;
            let sides = [width, height];
            if dark {
                return Some(crate::dark::render(
                    &session.doc,
                    page,
                    area,
                    sides,
                    &options,
                ));
            }
            let drawn = render_area_to(&session.doc, page, area, width, height, &options);
            Some(drawn.to_straight())
        })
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

    pub fn lock(&mut self, password: Option<&str>) -> Result<(), String> {
        self.lock = password.map(Lock::new).transpose()?;
        Ok(())
    }

    pub fn save(&self, name: &str) -> Result<Vec<u8>, String> {
        self.save_of(&self.session.doc, name)
    }

    pub fn losses(&self, name: &str, before: &[u8]) -> Result<Value, String> {
        let after = self.save(name)?;
        Ok(losses(before, &after, self.lock.as_ref()))
    }

    pub(crate) fn save_of(&self, document: &Document, name: &str) -> Result<Vec<u8>, String> {
        let document = &*needed(document);
        let is_open_text = OPEN_TEXT.contains(&&*ending(name));
        let password = self
            .lock
            .as_ref()
            .filter(|_| is_open_text)
            .map(Lock::password);
        let options = ExportOptions::default();
        if ending(name) == "rtf"
            && let Some(text) = whole(document, &|one| {
                save_bytes_with(name, one, password, &options)
            })?
        {
            return Ok(text.into_bytes());
        }
        let saved = save_bytes_with(name, document, password, &options)?;
        let saved = match &self.theme {
            _ if ending(name) == "md" => with_pictures(document, saved)?,
            Some(theme) => theme.back_in(saved),
            None => saved,
        };
        Lock::on(self.lock.as_ref(), name, saved)
    }
}
