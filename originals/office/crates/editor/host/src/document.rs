use crate::host::{CommandDescriptor, Editor, Outcome, Raster};
use crate::{EditorError, refusal};
use serde_json::{Value, json};
use wordcraft_engine::Session;
use wordcraft_engine::render::{RenderOptions, render_area};
use wordcraft_geom::Rect;

const MAX_OPEN_BYTES: usize = 96 * 1024 * 1024;
const MAX_TILE_POINTS: f32 = 4000.0;
const DEFAULT_AUTHOR: &str = "WordCraft User";

pub struct DocumentEditor {
    pub(crate) session: Session,
    per_run_history: bool,
    pub(crate) applied: Vec<crate::anchor::Applied>,
    pub(crate) me: Option<String>,
    name: String,
    author_name: String,
    revision: u64,
    pub(crate) pending: Option<crate::committed::Pending>,
}

fn command_error(e: impl std::fmt::Display) -> EditorError {
    EditorError::Command(e.to_string())
}

fn clamp_scale(query: &Value) -> f32 {
    let scale = query.get("scale").and_then(Value::as_f64).unwrap_or(1.0) as f32;
    if scale.is_finite() {
        scale.clamp(0.25, 4.0)
    } else {
        1.0
    }
}

fn num(query: &Value, key: &str) -> f32 {
    query
        .get(key)
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())
        .unwrap_or(0.0) as f32
}

impl DocumentEditor {
    pub(crate) fn run_tracked(
        &mut self,
        id: &str,
        params: Value,
        track: bool,
    ) -> Result<Outcome, EditorError> {
        if let Some(r) = refusal(id, &params) {
            return Err(EditorError::Refused(r.0));
        }
        if self.per_run_history {
            self.session.close_typing();
        }
        let before = self.mark(!is_local_edit(id), track);
        let result = self.session.run(id, &params).map_err(command_error)?;
        Ok(self.outcome(result, before))
    }

    pub fn open(name: &str, bytes: &[u8]) -> Result<Self, EditorError> {
        if bytes.len() > MAX_OPEN_BYTES {
            return Err(EditorError::Open(format!(
                "the file is {} bytes, over the {MAX_OPEN_BYTES} byte limit",
                bytes.len()
            )));
        }
        if name.ends_with(".docx") {
            crate::merge::require_safe_names(bytes).map_err(EditorError::Open)?;
        }
        let doc = wordcraft_engine::io::open_bytes(name, bytes).map_err(EditorError::Open)?;
        Ok(Self {
            session: Session::new(doc),
            per_run_history: false,
            applied: Vec::new(),
            me: None,
            name: name.to_string(),
            author_name: DEFAULT_AUTHOR.to_string(),
            revision: 1,
            pending: None,
        })
    }

    pub(crate) fn apply_author(&mut self, name: &str) {
        let wanted = if name.trim().is_empty() {
            DEFAULT_AUTHOR
        } else {
            name
        };
        let _ = self.session.run("file.setAuthor", &json!({"name": wanted}));
    }

    pub(crate) fn own_author(&self) -> &str {
        &self.author_name
    }

    pub(crate) fn pages_of(&mut self, selection: &wordcraft_engine::Selection) -> Vec<usize> {
        let layout = self.session.layout();
        let hint = self.session.page_hint;
        [&selection.anchor, &selection.focus]
            .into_iter()
            .filter_map(|pos| layout.caret_on(pos, hint).map(|c| c.page))
            .collect()
    }

    fn outcome(&mut self, result: Value, before: Mark) -> Outcome {
        let changed = self.session.rev() != before.rev;
        if changed {
            self.revision += 1;
        }
        let dirty_from_page = (changed && before.track).then(|| {
            let after = self.session.sel.clone();
            let mut pages = before.pages;
            pages.extend(self.pages_of(&after));
            if before.structural {
                0
            } else {
                pages.into_iter().min().unwrap_or(0)
            }
        });
        Outcome {
            result,
            revision: self.revision,
            changed,
            selection_changed: self.session.sel != before.selection,
            dirty: self.session.dirty,
            can_undo: self.session.undo_depth() > 0,
            can_redo: self.session.can_redo(),
            dirty_from_page,
        }
    }

    pub(crate) fn outcome_unchanged(&self) -> Outcome {
        Outcome {
            result: Value::Null,
            revision: self.revision,
            changed: false,
            selection_changed: false,
            dirty: self.session.dirty,
            can_undo: self.session.undo_depth() > 0,
            can_redo: self.session.can_redo(),
            dirty_from_page: None,
        }
    }

    pub(crate) fn outcome_rewound(&mut self, dirty_from_page: usize) -> Outcome {
        self.revision += 1;
        Outcome {
            changed: true,
            selection_changed: true,
            dirty_from_page: Some(dirty_from_page),
            ..self.outcome_unchanged()
        }
    }

    fn mark(&mut self, structural: bool, track: bool) -> Mark {
        let selection = self.session.sel.clone();
        let pages = if track {
            self.pages_of(&selection)
        } else {
            Vec::new()
        };
        Mark {
            rev: self.session.rev(),
            selection,
            pages,
            structural,
            track,
        }
    }
}

pub(crate) fn is_local_edit(id: &str) -> bool {
    ["text.", "format.", "para.", "caret.", "select."]
        .iter()
        .any(|p| id.starts_with(p))
}

struct Mark {
    rev: u64,
    selection: wordcraft_engine::Selection,
    pages: Vec<usize>,
    structural: bool,
    track: bool,
}

impl Editor for DocumentEditor {
    fn kind(&self) -> &'static str {
        "document"
    }

    fn run(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError> {
        self.run_tracked(id, params, true)
    }

    fn commands(&self) -> Vec<CommandDescriptor> {
        let registry = self.session.registry.clone();
        let in_body = self.session.sel.focus.story == wordcraft_engine::doc::StoryRef::Body;
        registry
            .all()
            .iter()
            .filter(|c| refusal(c.id, &Value::Null).is_none())
            .map(|c| {
                let reason = (c.enabled)(&self.session);
                CommandDescriptor {
                    id: c.id.into(),
                    label: c.label.into(),
                    location: c.location.into(),
                    shortcut: c.shortcut.into(),
                    params: c.params.into(),
                    enabled: reason.is_none(),
                    disabled_reason: reason.map(str::to_string),
                    replayable: c.mutates,
                    local_only: !c.mutates,
                    collab: crate::collab_class(c.id, c.mutates, in_body).to_string(),
                }
            })
            .collect()
    }

    fn view(&mut self, _query: &Value) -> Result<Value, EditorError> {
        let layout = self.session.layout();
        let sel = self.session.sel.clone();
        let hint = self.session.page_hint;
        let pages: Vec<Value> = layout
            .pages
            .iter()
            .map(|p| json!({"w": p.w, "h": p.h, "number": p.number}))
            .collect();
        let caret = layout.caret_on(&sel.focus, hint).map(|c| json!({"page": c.page, "x": c.x, "top": c.top, "height": c.height, "width": c.width}));
        let rects: Vec<Value> = if sel.is_collapsed() {
            Vec::new()
        } else {
            layout
                .selection_rects(&self.session.doc, &sel.anchor, &sel.focus, hint)
                .into_iter()
                .map(|(page, r)| json!({"page": page, "x": r.x, "y": r.y, "w": r.w, "h": r.h}))
                .collect()
        };
        Ok(
            json!({"revision": self.revision, "pages": pages, "caret": caret, "selection": rects, "layoutMs": layout.ms}),
        )
    }

    fn tile(&mut self, query: &Value) -> Result<Raster, EditorError> {
        let layout = self.session.layout();
        let page_index = query.get("page").and_then(Value::as_u64).unwrap_or(0) as usize;
        let page = layout
            .pages
            .get(page_index)
            .ok_or_else(|| EditorError::Query(format!("no page {page_index}")))?;
        let rect = Rect::new(
            num(query, "x"),
            num(query, "y"),
            num(query, "w").clamp(1.0, MAX_TILE_POINTS),
            num(query, "h").clamp(1.0, MAX_TILE_POINTS),
        );
        let rendered = render_area(
            &self.session.doc,
            page,
            rect,
            clamp_scale(query),
            &RenderOptions::default(),
        );
        Ok(Raster {
            width: rendered.width,
            height: rendered.height,
            rgba: rendered.to_straight(),
        })
    }

    fn state(&self) -> Value {
        json!({
            "kind": "document", "title": self.name, "revision": self.revision, "dirty": self.session.dirty,
            "canUndo": self.session.undo_depth() > 0, "canRedo": self.session.can_redo(), "undoDepth": self.session.undo_depth(),
            "words": self.session.word_count(), "selectedText": self.session.selected_text(),
        })
    }

    fn save(&mut self, format: &str) -> Result<Vec<u8>, EditorError> {
        let name = format!("document.{format}");
        wordcraft_engine::io::save_bytes(&name, &self.session.doc).map_err(EditorError::Save)
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn run_remote(&mut self, id: &str, params: Value) -> Result<Outcome, EditorError> {
        let kept = std::mem::replace(&mut self.session.prefs.autocorrect.enabled, false);
        let ran = self.run(id, params);
        self.session.prefs.autocorrect.enabled = kept;
        let mut outcome = ran?;
        self.session.reset_history();
        outcome.can_undo = false;
        outcome.can_redo = false;
        Ok(outcome)
    }

    fn set_per_run_history(&mut self, on: bool) {
        self.per_run_history = on;
    }

    fn set_author(&mut self, author: &str) {
        self.me = Some(author.to_string());
    }

    fn set_author_name(&mut self, name: &str) {
        self.author_name = name.to_string();
        self.apply_author(name);
    }

    fn set_autocorrect(&mut self, on: bool) {
        self.session.prefs.autocorrect.enabled = on;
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
        Ok(self.rewind_pending_op())
    }

    fn undo(&mut self) -> Result<Outcome, EditorError> {
        self.run("edit.undo", json!({}))
    }

    fn redo(&mut self) -> Result<Outcome, EditorError> {
        self.run("edit.redo", json!({}))
    }
}
