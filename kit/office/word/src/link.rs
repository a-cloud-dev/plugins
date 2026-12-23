use serde_json::{Value, json};
use wordcraft_engine::cmd::insert::bookmark_range;

use crate::Editor;

pub const FOLLOW: &str = "surface.follow";

impl Editor {
    pub(crate) fn link(&self) -> Option<&str> {
        let focus = &self.session.sel.focus;
        let paragraph = self.session.doc.para_at(focus)?;
        let after = paragraph.props_of_char(focus.off).link.as_deref();
        after.or_else(|| paragraph.props_at(focus.off).link.as_deref())
    }

    pub(crate) fn follow(&mut self) -> Result<Value, String> {
        let Some(link) = self.link().map(str::to_owned) else {
            return Ok(json!({ "value": null, "requests": [] }));
        };
        let Some(name) = link.strip_prefix('#') else {
            let request = json!({ "open": "address", "address": link });
            return Ok(json!({ "value": null, "requests": [request] }));
        };
        let (from, _) = bookmark_range(&self.session.doc, name)
            .ok_or_else(|| format!("bookmark {name} is not in the document"))?;
        self.run("caret.set", &json!({ "pos": from }))
    }
}
