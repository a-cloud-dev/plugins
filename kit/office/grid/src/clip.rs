use serde_json::{Value as Json, json};

use crate::editor::Editor;

impl Editor {
    pub fn copied(&mut self, cut: bool) -> Json {
        let id = if cut { "edit.cut" } else { "edit.copy" };
        let Ok(copied) = self.session.run(id, json!({ "html": true })) else {
            return Json::Null;
        };
        let original = copied["text"].as_str().unwrap_or_default().to_string();
        let shown = fields(&original, |field| self.language.edited(field));
        self.copied = Some((shown.clone(), original));
        json!({ "text": shown, "html": copied["html"] })
    }

    pub fn prepared(&mut self) -> Json {
        let held = self.session.clipboard.clone();
        let copied = self.copied(false);
        self.session.clipboard = held;
        copied
    }

    pub(crate) fn paste(&mut self, mut params: Json) -> Result<Json, String> {
        let text = params["text"]
            .as_str()
            .map(|text| text.replace("\r\n", "\n"));
        if let Some(text) = text {
            let trimmed = text.trim_end_matches('\n');
            let own = self
                .copied
                .as_ref()
                .filter(|(shown, _)| shown.trim_end_matches('\n') == trimmed);
            let text = match own {
                Some((_, original)) => original.clone(),
                None => fields(&text, |field| self.language.typed(field)),
            };
            params["text"] = Json::from(text);
        }
        self.session.run("edit.paste", params)
    }
}

fn fields(text: &str, change: impl Fn(&str) -> String) -> String {
    text.split('\n')
        .map(|line| line.split('\t').map(&change).collect::<Vec<_>>().join("\t"))
        .collect::<Vec<_>>()
        .join("\n")
}
