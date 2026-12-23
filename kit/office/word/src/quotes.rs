use office_bridge::{german, german_quote};
use serde_json::{Value, json};

use crate::Editor;

pub const INSERT: &str = "text.insert";

const TRIGGERS: &[&str] = &[" ", ",", ".", ";", ":", "!", "?"];

fn address(word: &str) -> bool {
    word == "www" || word.starts_with("www.") || word.starts_with("http") || word.contains('@')
}

impl Editor {
    pub(crate) fn after_an_address(&self, params: &Value) -> bool {
        let (start, _) = self.session.sel.ordered();
        let paragraph = self.session.doc.para_at(&start);
        let before = paragraph.and_then(|paragraph| paragraph.text.get(..start.off));
        let word = before.and_then(|text| text.rsplit(char::is_whitespace).next());
        params["text"]
            .as_str()
            .is_some_and(|text| TRIGGERS.contains(&text))
            && word.is_some_and(address)
    }

    pub(crate) fn quoted(&self, params: &Value) -> Option<Value> {
        let switches = &self.session.prefs.autocorrect;
        if !(switches.enabled && switches.smart_quotes) {
            return None;
        }
        let (start, _) = self.session.sel.ordered();
        let document = &self.session.doc;
        let paragraph = document.para_at(&start)?;
        let written = paragraph.props_of_char(start.off.saturating_sub(1));
        let look = document
            .styles
            .resolve_char(paragraph.props.style.as_deref(), written);
        if !german(look.lang.as_deref().unwrap_or_default()) {
            return None;
        }
        let quote = german_quote(paragraph.text.get(..start.off)?, params["text"].as_str()?)?;
        Some(json!({ "text": quote }))
    }
}
