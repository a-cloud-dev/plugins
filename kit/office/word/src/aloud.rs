use serde_json::{Value, json};
use wordcraft_engine::speech::sentences;

use crate::Editor;

pub const SENTENCES: &str = "surface.sentences";

impl Editor {
    pub(crate) fn sentences(&self) -> Value {
        let selection = &self.session.sel;
        let (start, end) = selection.ordered();
        let last = (!selection.is_collapsed()).then_some(&end);
        let list: Vec<Value> = sentences(&self.session.doc, &start, last, true)
            .into_iter()
            .map(|sentence| {
                json!({
                    "text": sentence.text,
                    "lang": sentence.lang,
                    "anchor": sentence.start,
                    "focus": sentence.end,
                })
            })
            .collect();
        json!({ "value": list, "requests": [] })
    }
}
