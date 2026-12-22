use crate::command_text::{location_of, params_text, portable_shortcut};
use crate::host::{CommandDescriptor, Editor, Outcome, Raster};
use crate::spreadsheet_collab::{Applied, class_of};
use crate::{EditorError, refusal};
use gridcraft_engine::io::{open_bytes, save_bytes};
use gridcraft_engine::{DocState, Selection, Session, Trust, find_command};
use serde_json::{Value, json};
use std::sync::Arc;

const MAX_OPEN_BYTES: usize = 96 * 1024 * 1024;

const NEEDS_THE_APP: &[&str] = &[
    "view.newWindow",
    "view.arrangeAll",
    "view.hideWindow",
    "view.unhideWindow",
    "view.switchWindows",
    "view.macros",
    "home.addIns",
    "data.getData",
    "data.fromTextCsv",
    "data.fromTableRange",
    "data.queriesConnections",
    "data.refreshAll",
    "data.analysisToolPak",
    "data.solver",
];

fn available(id: &str) -> bool {
    refusal(id, &Value::Null).is_none() && !NEEDS_THE_APP.contains(&id)
}

pub struct SpreadsheetEditor {
    pub(crate) session: Session,
    pub(crate) applied: Vec<Applied>,
    pub(crate) me: Option<String>,
    pub(crate) name: String,
    pub(crate) revision: u64,
    pub(crate) pending: Option<DocState>,
}

pub(crate) fn command_error(e: impl std::fmt::Display) -> EditorError {
    EditorError::Command(e.to_string())
}

impl SpreadsheetEditor {
    pub fn open(name: &str, bytes: &[u8]) -> Result<Self, EditorError> {
        if bytes.len() > MAX_OPEN_BYTES {
            return Err(EditorError::Open(format!(
                "the file is {} bytes, over the {MAX_OPEN_BYTES} byte limit",
                bytes.len()
            )));
        }
        let (workbook, _warnings) =
            open_bytes(name, bytes).map_err(|e| EditorError::Open(e.to_string()))?;
        let mut session = Session::new();
        session.add_document(DocState::new(
            workbook,
            None,
            name.to_string(),
            Trust::FromFile,
        ));
        Ok(Self {
            session,
            applied: Vec::new(),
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

    pub(crate) fn workbook_ptr(&self) -> Option<Arc<gridcraft_engine::model::Workbook>> {
        self.session.active().map(|d| d.wb.clone())
    }

    pub(crate) fn run_checked(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError> {
        if let Some(r) = refusal(id, &params) {
            return Err(EditorError::Refused(r.0));
        }
        if !available(id) {
            return Err(EditorError::Refused(format!(
                "`{id}` is not available in the browser host"
            )));
        }
        let before = (self.workbook_ptr(), self.selection());
        let result = self.session.execute(id, params).map_err(command_error)?;
        let changed = match (&before.0, self.workbook_ptr()) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, &b),
            _ => false,
        };
        if changed {
            self.revision += 1;
        }
        Ok(self.outcome(result, changed, before.1 != self.selection()))
    }

    fn outcome(&self, result: Value, changed: bool, selection_changed: bool) -> Outcome {
        let doc = self.session.active();
        Outcome {
            result,
            revision: self.revision,
            changed,
            selection_changed,
            dirty: doc.is_some_and(DocState::is_dirty),
            can_undo: doc.is_some_and(|d| !d.undo.is_empty()),
            can_redo: doc.is_some_and(|d| !d.redo.is_empty()),
            dirty_from_page: None,
        }
    }
}

impl Editor for SpreadsheetEditor {
    fn kind(&self) -> &'static str {
        "spreadsheet"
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
        self.window(query)
    }

    fn tile(&mut self, _query: &Value) -> Result<Raster, EditorError> {
        Err(EditorError::Unsupported(
            "the grid is drawn by the page from `view`; it has no raster tiles".into(),
        ))
    }

    fn state(&self) -> Value {
        let doc = self.session.active();
        json!({
            "kind": "spreadsheet", "title": self.name, "revision": self.revision,
            "dirty": doc.is_some_and(DocState::is_dirty),
            "canUndo": doc.is_some_and(|d| !d.undo.is_empty()),
            "canRedo": doc.is_some_and(|d| !d.redo.is_empty()),
            "undoDepth": doc.map_or(0, |d| d.undo.len()),
            "words": 0, "selectedText": "",
        })
    }

    fn save(&mut self, format: &str) -> Result<Vec<u8>, EditorError> {
        let doc = self
            .session
            .active()
            .ok_or_else(|| EditorError::Save("no workbook".into()))?;
        save_bytes(&doc.wb, &format!("workbook.{format}"))
            .map_err(|e| EditorError::Save(e.to_string()))
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn run_remote(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError> {
        let mut outcome = self.run_checked(id, params)?;
        if let Some(doc) = self.session.active_mut() {
            doc.undo.clear();
            doc.redo.clear();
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
