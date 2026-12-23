use deckcraft_engine::cmd::text::body_of;
use deckcraft_engine::model::edit::props_at;
use office_bridge::{german, german_quote};

use crate::Editor;
use crate::language::Language;

impl Editor {
    pub(crate) fn quoted(&self, sign: &str) -> Option<&'static str> {
        if !self.session.prefs.smart_quotes {
            return None;
        }
        let state = self.state()?;
        let chosen = state.selection.text.as_ref()?;
        let body = body_of(state, chosen)?;
        let (start, _) = chosen.ordered();
        let language = props_at(body, start).lang;
        let speaks = language.map_or(self.language == Language::German, |tag| german(&tag));
        let line = body.paragraphs.get(start.0).map(|line| line.text())?;
        let before: String = line.chars().take(start.1).collect();
        speaks.then(|| german_quote(&before, sign)).flatten()
    }
}
