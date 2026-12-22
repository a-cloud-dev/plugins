use crate::EditorError;
use crate::anchor::{Anchor, Applied, map_pos, through_concurrent};
use crate::diff::{Hint, blocks_edit};
use crate::document::DocumentEditor;
use crate::host::{CommittedOp, Outcome, PendingOp};
use serde_json::Value;
use wordcraft_engine::Selection;

const AT: &str = "@at";

impl DocumentEditor {
    pub fn outline(&self) -> Vec<String> {
        self.session
            .doc
            .body
            .iter()
            .map(|block| match &**block {
                wordcraft_engine::doc::Block::Para(p) => p.text.clone(),
                wordcraft_engine::doc::Block::Table(t) => format!("<table {} rows>", t.rows.len()),
            })
            .collect()
    }

    pub fn text_at(&self, path: &[u32]) -> Option<String> {
        let pos = wordcraft_engine::doc::Pos::new(
            wordcraft_engine::doc::StoryRef::Body,
            wordcraft_engine::doc::Path(path.to_vec()),
            0,
        );
        self.session.doc.para_at(&pos).map(|p| p.text.clone())
    }

    pub(crate) fn anchor_params(&self, params: Value) -> Value {
        let sel = &self.session.sel;
        let anchor = Anchor {
            anchor: sel.anchor.clone(),
            focus: sel.focus.clone(),
        };
        let mut object = match params {
            Value::Object(object) => object,
            _ => serde_json::Map::new(),
        };
        if let Ok(at) = serde_json::to_value(anchor) {
            object.insert(AT.to_string(), at);
        }
        Value::Object(object)
    }

    pub(crate) fn apply_committed_op(&mut self, op: &CommittedOp) -> Result<Outcome, EditorError> {
        self.apply_op(
            Some(op.seq),
            op.base_seq,
            &op.author,
            &op.name,
            &op.command,
            &op.params,
        )
    }

    pub(crate) fn apply_pending_op(&mut self, op: &PendingOp) -> Result<Outcome, EditorError> {
        if self.pending.is_none() {
            self.pending = Some(self.snapshot_pending());
        }
        let structural = !crate::document::is_local_edit(&op.command);
        if let Some(pending) = self.pending.as_mut() {
            pending.structural |= structural;
        }
        self.apply_op(
            None,
            op.base_seq,
            &op.author,
            &op.name,
            &op.command,
            &op.params,
        )
    }

    fn apply_op(
        &mut self,
        seq: Option<i64>,
        base_seq: i64,
        author: &str,
        name: &str,
        command: &str,
        params: &Value,
    ) -> Result<Outcome, EditorError> {
        let mut params = params.clone();
        let at = params
            .as_object_mut()
            .and_then(|object| object.remove(AT))
            .and_then(|value| serde_json::from_value::<Anchor>(value).ok());
        let local = self.session.sel.clone();
        if let Some(at) = at {
            let mapped = through_concurrent(at, &self.applied, base_seq, author, &self.session.doc);
            self.session.sel = Selection {
                anchor: mapped.anchor,
                focus: mapped.focus,
            };
        }
        let before = self.session.doc.body.clone();
        let hint_path = self.session.sel.focus.path.0.clone();
        let kept = std::mem::replace(&mut self.session.prefs.autocorrect.enabled, false);
        self.apply_author(name);
        let outcome = self.run_tracked(command, params, false);
        let own = self.own_author().to_string();
        self.apply_author(&own);
        self.session.prefs.autocorrect.enabled = kept;
        let hint = Hint {
            path: hint_path,
            after: ends_after(command),
        };
        let edit = blocks_edit(&before, &self.session.doc.body, &[], &hint);
        if let Some(seq) = seq {
            self.applied.push(Applied {
                seq,
                author: author.to_string(),
                edit: edit.clone(),
            });
        }
        if seq.is_some() && self.me.as_deref().is_some_and(|me| me != author) {
            let doc = &self.session.doc;
            self.session.sel = Selection {
                anchor: doc.clamp(&map_pos(&local.anchor, &edit)),
                focus: doc.clamp(&map_pos(&local.focus, &edit)),
            };
        }
        outcome
    }

    fn snapshot_pending(&mut self) -> Pending {
        let selection = self.session.sel.clone();
        Pending {
            doc: self.session.doc.clone(),
            pages: self.pages_of(&selection),
            selection,
            structural: false,
        }
    }

    pub(crate) fn rewind_pending_op(&mut self) -> Outcome {
        let Some(pending) = self.pending.take() else {
            return self.outcome_unchanged();
        };
        let after = self.session.sel.clone();
        let mut pages = self.pages_of(&after);
        self.session.doc = pending.doc;
        self.session.set_selection(pending.selection);
        self.session.touch();
        self.session.reset_history();
        pages.extend(pending.pages);
        let dirty_from_page = if pending.structural {
            0
        } else {
            pages.into_iter().min().unwrap_or(0)
        };
        self.outcome_rewound(dirty_from_page)
    }
}

pub(crate) struct Pending {
    doc: wordcraft_engine::doc::Document,
    selection: Selection,
    pages: Vec<usize>,
    structural: bool,
}

fn ends_after(command: &str) -> bool {
    ["Below", "Right", "After", "newParagraph"]
        .iter()
        .any(|suffix| command.ends_with(suffix))
}
