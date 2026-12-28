use serde_json::{Value, json};
use wordcraft_engine::cmd::protect::{editing_restricted, state};
use wordcraft_engine::doc::{Path, PermRange, StoryRef};

use crate::Editor;

pub const GUARD: &str = "surface.guard";

const PROTECTED: &str = "the document is protected";
const TRACKED: &str = "trackedChanges";

impl Editor {
    pub(crate) fn guard(&mut self) -> Value {
        let layout = self.laid();
        let document = &self.session.doc;
        let hint = self.session.page_hint;
        let marks: Vec<Value> = document
            .perm_ranges()
            .iter()
            .filter(|range| self.is_open_to_me(range))
            .flat_map(|range| layout.selection_rects(document, &range.start, &range.end, hint))
            .map(|(page, area)| json!([page, area.x, area.y, area.w, area.h]))
            .collect();
        let mut told = state(&self.session);
        told["marks"] = json!(marks);
        json!({ "value": told })
    }

    fn is_open_to_me(&self, range: &PermRange) -> bool {
        let author = self.session.author.trim();
        let own = !range.editor.is_empty() && range.editor.eq_ignore_ascii_case(author);
        range.everyone() || own
    }

    pub(crate) fn may_change_all(&self, id: &str) -> Result<(), String> {
        if let Some(reason) = self.session.why_disabled(id) {
            return Err(reason.into());
        }
        if editing_restricted(&self.session.doc) {
            return Err(PROTECTED.into());
        }
        Ok(())
    }

    pub(crate) fn must_track(&self) -> bool {
        self.session.doc.settings.protection.as_deref() == Some(TRACKED)
    }

    fn is_free(&self, story: StoryRef, table: &Path) -> bool {
        let ranges = self.session.doc.perm_ranges();
        ranges.iter().any(|range| {
            let (from, to) = (&range.start, &range.end);
            self.is_open_to_me(range)
                && (from.story, to.story) == (story, story)
                && from.path.0 < table.0
                && to.path.0 > table.0
                && !to.path.0.starts_with(&table.0)
        })
    }

    pub(crate) fn may_change_table(
        &self,
        id: &str,
        story: StoryRef,
        table: &Path,
    ) -> Result<(), String> {
        if let Some(reason) = self.session.why_disabled(id) {
            return Err(reason.into());
        }
        let document = &self.session.doc;
        let is_form = document.settings.protection.as_deref() == Some("forms");
        if editing_restricted(document)
            && !self.must_track()
            && (is_form || !self.is_free(story, table))
        {
            return Err(PROTECTED.into());
        }
        Ok(())
    }

    pub(crate) fn may_change_untracked(&self) -> Result<(), String> {
        if self.must_track() {
            return Err(PROTECTED.into());
        }
        Ok(())
    }
}
