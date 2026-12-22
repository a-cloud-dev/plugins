use crate::command_text::{location_of, params_text, portable_shortcut};
use crate::host::{CommandDescriptor, Editor, Outcome, Raster};
use crate::presentation_collab::{class_of, hidden};
use crate::{EditorError, refusal};
use deckcraft_engine::cmd::file::{open_presentation, save_bytes};
use deckcraft_engine::render::{RenderOpts, render_slide};
use deckcraft_engine::{DocState, Selection, Session, find_command};
use serde_json::{Value, json};
use std::sync::Arc;

const MAX_OPEN_BYTES: usize = 96 * 1024 * 1024;
const MAX_SIDE: f64 = 4000.0;

pub struct PresentationEditor {
    pub(crate) session: Session,
    pub(crate) me: Option<String>,
    pub(crate) name: String,
    pub(crate) revision: u64,
    pub(crate) pending: Option<(Arc<deckcraft_engine::model::Presentation>, Selection)>,
}

pub(crate) fn command_error(e: impl std::fmt::Display) -> EditorError {
    EditorError::Command(e.to_string())
}

fn available(id: &str) -> bool {
    refusal(id, &Value::Null).is_none() && !hidden(id)
}

fn number(query: &Value, key: &str, default: f64) -> f64 {
    query
        .get(key)
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}

impl PresentationEditor {
    pub fn open(name: &str, bytes: &[u8]) -> Result<Self, EditorError> {
        if bytes.len() > MAX_OPEN_BYTES {
            return Err(EditorError::Open(format!(
                "the file is {} bytes, over the {MAX_OPEN_BYTES} byte limit",
                bytes.len()
            )));
        }
        let doc = open_presentation(name, bytes).map_err(|e| EditorError::Open(e.to_string()))?;
        let mut session = Session::new();
        session.add_document(DocState::new(doc, None, name.to_string()));
        Ok(Self {
            session,
            me: None,
            name: name.to_string(),
            revision: 1,
            pending: None,
        })
    }

    pub(crate) fn selection(&self) -> Selection {
        self.session
            .active()
            .map(|d| d.selection.clone())
            .unwrap_or_default()
    }

    fn document(&self) -> Option<Arc<deckcraft_engine::model::Presentation>> {
        self.session.active().map(|d| d.doc.clone())
    }

    pub(crate) fn run_checked(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError> {
        if let Some(r) = refusal(id, &params) {
            return Err(EditorError::Refused(r.0));
        }
        if hidden(id) {
            return Err(EditorError::Refused(format!(
                "`{id}` is not available in the browser host"
            )));
        }
        let params = numeric_ids(params);
        let before = (self.document(), self.selection());
        let result = self.session.execute(id, &params).map_err(command_error)?;
        let changed = match (&before.0, self.document()) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, &b),
            _ => false,
        };
        if changed {
            self.revision += 1;
        }
        Ok(self.outcome(result, changed, before.1 != self.selection()))
    }

    pub(crate) fn rewound(&self) -> Outcome {
        self.outcome(Value::Null, true, true)
    }

    fn outcome(&self, result: Value, changed: bool, selection_changed: bool) -> Outcome {
        let doc = self.session.active();
        Outcome {
            result,
            revision: self.revision,
            changed,
            selection_changed,
            dirty: doc.is_some_and(DocState::is_dirty),
            can_undo: doc.is_some_and(|d| !d.history.undo.is_empty()),
            can_redo: doc.is_some_and(|d| !d.history.redo.is_empty()),
            dirty_from_page: None,
        }
    }
}

fn numeric(value: &Value) -> Value {
    value
        .as_str()
        .and_then(|text| text.parse::<u64>().ok())
        .map_or_else(|| value.clone(), Value::from)
}

fn numeric_ids(mut params: Value) -> Value {
    if let Some(map) = params.as_object_mut() {
        if let Some(one) = map.get_mut("id") {
            *one = numeric(one);
        }
        if let Some(Value::Array(many)) = map.get_mut("ids") {
            many.iter_mut().for_each(|item| *item = numeric(item));
        }
    }
    params
}

impl Editor for PresentationEditor {
    fn kind(&self) -> &'static str {
        "presentation"
    }

    fn run(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError> {
        self.run_checked(id, params)
    }

    fn commands(&self) -> Vec<CommandDescriptor> {
        self.session
            .commands()
            .into_iter()
            .filter(|c| available(c.id))
            .map(|c| {
                let undoable = find_command(c.id).is_some_and(|s| s.undoable);
                CommandDescriptor {
                    id: c.id.into(),
                    label: c.label.into(),
                    location: location_of(&c.menu),
                    shortcut: portable_shortcut(c.shortcut.unwrap_or_default()),
                    params: params_text(c.params),
                    enabled: c.enabled,
                    disabled_reason: c.disabled_reason,
                    replayable: undoable,
                    local_only: !undoable,
                    collab: class_of(c.id, undoable).into(),
                }
            })
            .collect()
    }

    fn view(&mut self, query: &Value) -> Result<Value, EditorError> {
        self.slides_view(query)
    }

    fn tile(&mut self, query: &Value) -> Result<Raster, EditorError> {
        let doc = self
            .document()
            .ok_or_else(|| EditorError::Query("no presentation".into()))?;
        let page = query.get("page").and_then(Value::as_u64).unwrap_or(0);
        let index = usize::try_from(page).unwrap_or(0);
        if index >= doc.slides.len() {
            return Err(EditorError::Query(format!("no slide {index}")));
        }
        let scale = number(query, "scale", 1.0).clamp(0.25, 4.0);
        let longest = doc.slide_size.width.max(doc.slide_size.height) * scale;
        let scale = if longest > MAX_SIDE {
            scale * MAX_SIDE / longest
        } else {
            scale
        };
        let opts = RenderOpts {
            scale,
            edit: true,
            ..RenderOpts::default()
        };
        let image = render_slide(&doc, index, &opts);
        Ok(Raster {
            width: image.width,
            height: image.height,
            rgba: image.to_straight(),
        })
    }

    fn state(&self) -> Value {
        let doc = self.session.active();
        json!({
            "kind": "presentation", "title": self.name, "revision": self.revision,
            "dirty": doc.is_some_and(DocState::is_dirty),
            "canUndo": doc.is_some_and(|d| !d.history.undo.is_empty()),
            "canRedo": doc.is_some_and(|d| !d.history.redo.is_empty()),
            "undoDepth": doc.map_or(0, |d| d.history.undo.len()),
            "words": 0, "selectedText": "",
        })
    }

    fn save(&mut self, format: &str) -> Result<Vec<u8>, EditorError> {
        let doc = self
            .session
            .active()
            .ok_or_else(|| EditorError::Save("no presentation".into()))?;
        save_bytes(&doc.doc, format).map_err(|e| EditorError::Save(e.to_string()))
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn run_remote(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError> {
        let mut outcome = self.run_checked(id, params)?;
        if let Some(doc) = self.session.active_mut() {
            doc.history.undo.clear();
            doc.history.redo.clear();
        }
        outcome.can_undo = false;
        outcome.can_redo = false;
        Ok(outcome)
    }

    fn set_per_run_history(&mut self, _on: bool) {}

    fn set_author(&mut self, author: &str) {
        self.me = Some(author.to_string());
    }

    fn anchored_params(&self, params: Value) -> Value {
        self.anchor_params(params)
    }

    fn apply_committed(&mut self, op: &crate::CommittedOp) -> Result<Outcome, EditorError> {
        self.apply_committed_op(op)
    }

    fn apply_pending(&mut self, op: &crate::PendingOp) -> Result<Outcome, EditorError> {
        self.apply_pending_op(op)
    }

    fn rewind_pending(&mut self) -> Result<Outcome, EditorError> {
        self.rewind_pending_op()
    }

    fn undo(&mut self) -> Result<Outcome, EditorError> {
        self.run_checked("edit.undo", json!({}))
    }

    fn redo(&mut self) -> Result<Outcome, EditorError> {
        self.run_checked("edit.redo", json!({}))
    }
}
