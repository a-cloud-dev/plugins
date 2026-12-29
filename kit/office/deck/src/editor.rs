use std::sync::Arc;

use deckcraft_engine::cmd::file::{add_opened, open_checked, pdf_bytes, save_bytes};
use deckcraft_engine::model::Presentation;
use deckcraft_engine::{DocState, Session, Target, command_specs};
use office_bridge::together::Room;
use office_bridge::{Lock, Numbered, Speller, fits, losses, reserved};
use serde_json::{Value, json};

use crate::clock::dated;
use crate::compress::COMPRESS;
use crate::faithful::centred;
use crate::frames::refuses;
use crate::language::Language;
use crate::outline::Stamps;
use crate::remark::Kept;
use crate::show::Show;
use crate::together::Deck;
use crate::tones::{recognised, spelled};
use crate::touch::stepping;
use crate::typing::Typed;

const MOTIONS: [&str; 2] = ["animation.add", "animation.set"];

pub struct Editor {
    pub(crate) session: Session,
    pub(crate) language: Language,
    pub(crate) stamps: Stamps,
    pub(crate) show: Option<Show>,
    pub(crate) room: Option<Room<Deck>>,
    pub(crate) trimmed: u64,
    pub(crate) typed: Option<Typed>,
    pub(crate) remark: Option<Kept>,
    pub(crate) speller: Speller,
    edits: (u64, Option<Arc<Presentation>>),
    numbered: Numbered,
    pub(crate) lock: Option<Lock>,
}

impl Editor {
    pub fn open(name: &str, bytes: &[u8], password: Option<&str>) -> Result<Self, String> {
        fits(bytes)?;
        let (bytes, lock) = Lock::of(bytes, password)?;
        let bytes = &*bytes;
        let (document, damage) = open_checked(name, bytes).map_err(|error| error.to_string())?;
        let document = recognised(document);
        if document.slides.is_empty() && !damage.slides.is_empty() {
            return Err("the slides of this file cannot be read".into());
        }
        let mut session = Session::new();
        session.mac_keys = false;
        add_opened(&mut session, name, None, document);
        Ok(Self {
            session,
            language: Language::default(),
            stamps: Stamps::default(),
            show: None,
            room: None,
            trimmed: 0,
            typed: None,
            remark: None,
            speller: Speller::with_english(),
            edits: (0, None),
            numbered: Numbered::of(bytes),
            lock,
        })
    }

    pub fn speak(&mut self, tag: &str) {
        self.language = Language::of(tag);
    }

    pub(crate) fn count_edits(&mut self) -> u64 {
        let now = self.session.active().map(|state| state.doc.clone());
        let (count, before) = &mut self.edits;
        let same = match (&*before, &now) {
            (Some(before), Some(now)) => Arc::ptr_eq(before, now),
            (None, _) => true,
            _ => false,
        };
        if !same {
            *count += 1;
        }
        *before = now;
        *count
    }

    pub(crate) fn state(&self) -> Option<&DocState> {
        self.session.active()
    }

    pub fn run(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        let id = stepping(id, params).unwrap_or(id);
        self.frames_hold(id, params)?;
        if let Some(done) = self.shared(id, params) {
            return done;
        }
        let before = self.written();
        let done = self.run_alone(id, params);
        self.wrote(before);
        done
    }

    pub(crate) fn run_alone(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        if let Some(done) = self.of_cells(id, params) {
            return done.map(|value| json!({ "value": value, "requests": [] }));
        }
        let before = self.state().map(|state| state.doc.clone());
        let params = &*self.complete(id, params);
        let stood = self.stood(id);
        let mut value = match self.touch(id, params) {
            Some(result) => result?,
            None if reserved(id) => return Err(format!("{id} is not available here")),
            None => self
                .session
                .execute(id, params)
                .map_err(|error| error.to_string())?,
        };
        self.points_follow(before.as_ref());
        self.stays_dressed(id, params, before.as_ref());
        self.stays_there(stood, &value);
        self.date_shown(id, params)?;
        if MOTIONS.contains(&id) {
            self.coloured()?;
        }
        if id == COMPRESS {
            value["left"] = json!(self.cut_for_good(params)?);
        }
        if id == "chart.options" && params.get("palette").is_some() {
            self.repainted(params)?;
        }
        let requests = std::mem::take(&mut self.session.ui_requests);
        Ok(json!({ "value": value, "requests": requests }))
    }

    pub fn ask(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        self.kept(|editor| editor.run_alone(id, params))
    }

    pub(crate) fn supposed(
        &mut self,
        id: &str,
        params: &Value,
    ) -> Option<(Arc<Presentation>, Target, usize)> {
        self.kept(|editor| {
            editor.run_alone(id, params).ok()?;
            let state = editor.state()?;
            Some((
                state.doc.clone(),
                state.selection.target,
                state.selection.slide,
            ))
        })
    }

    pub(crate) fn settled(
        &mut self,
        act: impl FnOnce(&mut Self) -> Result<Value, String>,
    ) -> Result<Value, String> {
        let before = self.state().map(|state| {
            (
                state.doc.clone(),
                state.selection.clone(),
                state.history.clone(),
            )
        });
        let answer = act(self);
        if let (Some((document, selection, history)), Some(state)) =
            (before, self.session.active_mut())
        {
            if answer.is_err() {
                state.doc = document;
                state.selection = selection;
                state.history = history;
            } else if let Some(first) = state
                .history
                .undo
                .iter()
                .rposition(|entry| Arc::ptr_eq(&entry.doc, &document))
            {
                state.history.undo.truncate(first + 1);
            }
        }
        answer
    }

    pub(crate) fn kept<T>(&mut self, act: impl FnOnce(&mut Self) -> T) -> T {
        let kept = self.state().map(|state| {
            (
                state.doc.clone(),
                state.selection.clone(),
                state.history.clone(),
                state.revision,
            )
        });
        let answer = act(self);
        if let (Some((document, selection, history, revision)), Some(state)) =
            (kept, self.session.active_mut())
        {
            state.doc = document;
            state.selection = selection;
            state.history = history;
            state.revision = revision;
        }
        answer
    }

    pub fn commands(&self) -> Value {
        command_specs()
            .iter()
            .filter(|command| !reserved(command.id))
            .map(|command| {
                json!({
                    "id": command.id,
                    "label": command.label,
                    "location": command.menu,
                    "shortcut": command.shortcut.map(|keys| keys.replace("Cmd", "Mod")),
                    "changes": command.undoable,
                })
            })
            .collect()
    }

    pub fn disabled(&self) -> Value {
        let grouped = self.state().is_some_and(|state| {
            let slide = state.doc.slides.get(state.selection.slide);
            let chosen = |id| slide.and_then(|slide| slide.shape(id));
            let mut shapes = state.selection.shapes.iter();
            shapes.any(|id| {
                chosen(*id).is_some_and(|shape| shape.is_group() || shape.diagram.is_some())
            })
        });
        self.session
            .commands()
            .into_iter()
            .filter(|command| {
                let refused = self.state().is_some_and(|state| refuses(state, command.id));
                !command.enabled || refused || (command.id == "arrange.ungroup" && !grouped)
            })
            .filter(|command| !reserved(command.id))
            .map(|command| command.id)
            .collect()
    }

    pub fn prepared(&mut self, slides: bool) -> Value {
        let params = if slides {
            json!({ "scope": "slides" })
        } else {
            json!({})
        };
        let held = self.session.clipboard.clone();
        let copied = self.session.execute("edit.copy", &params);
        self.session.clipboard = held;
        copied.unwrap_or(Value::Null)
    }

    pub fn lock(&mut self, password: Option<&str>) -> Result<(), String> {
        self.lock = password.map(Lock::new).transpose()?;
        Ok(())
    }

    pub fn save(&self, name: &str) -> Result<Vec<u8>, String> {
        let state = self.state().ok_or("no file is open")?;
        self.save_of(&state.doc, name)
    }

    pub fn losses(&self, name: &str, before: &[u8]) -> Result<Value, String> {
        let after = self.save(name)?;
        Ok(losses(before, &after, self.lock.as_ref()))
    }

    pub(crate) fn save_of(&self, document: &Presentation, name: &str) -> Result<Vec<u8>, String> {
        let format = name.rsplit('.').next().unwrap_or_default().to_lowercase();
        let format = if format == "potx" || format == "ppsx" {
            format
        } else {
            "pptx".into()
        };
        let saved =
            save_bytes(&centred(spelled(document)), &format).map_err(|error| error.to_string())?;
        Lock::on(self.lock.as_ref(), name, self.numbered.back_in(saved))
    }

    pub fn pdf(&self, options: &Value) -> Result<Vec<u8>, String> {
        let state = self.state().ok_or("no file is open")?;
        pdf_bytes(&dated(&state.doc), options).map_err(|error| error.to_string())
    }
}
