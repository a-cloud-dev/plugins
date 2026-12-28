use wordcraft_engine::cmd::protect::editing_restricted;
use wordcraft_engine::doc::{Path, StoryRef};

use crate::Editor;

const PROTECTED: &str = "the document is protected";
const TRACKED: &str = "trackedChanges";

impl Editor {
    pub(crate) fn must_track(&self) -> bool {
        self.session.doc.settings.protection.as_deref() == Some(TRACKED)
    }

    fn is_free(&self, story: StoryRef, table: &Path) -> bool {
        let author = self.session.author.trim();
        let ranges = self.session.doc.perm_ranges();
        ranges.iter().any(|range| {
            let own = !range.editor.is_empty() && range.editor.eq_ignore_ascii_case(author);
            let (from, to) = (&range.start, &range.end);
            (range.everyone() || own)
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
