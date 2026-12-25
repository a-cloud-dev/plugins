use office_bridge::{german, read};
use serde_json::{Value, json};
use wordcraft_engine::doc::{Pos, StoryRef};
use wordcraft_engine::proof::missing_dictionary;

use crate::Editor;

pub const TEXTS: &str = "surface.texts";
pub const MEND: &str = "surface.mend";
const LEAST: usize = 2;

fn byte(text: &str, count: usize) -> usize {
    text.char_indices()
        .nth(count)
        .map_or(text.len(), |(at, _)| at)
}

impl Editor {
    fn tongue(&self, paragraph: &wordcraft_engine::doc::Paragraph) -> Option<String> {
        let style = paragraph.props.style.as_deref();
        let styles = &self.session.doc.styles;
        paragraph.run_ranges().into_iter().find_map(|(range, own)| {
            let written = paragraph.text.get(range)?;
            let props = styles.resolve_char_in(style, None, own);
            let read = !props.no_proof && written.chars().any(char::is_alphabetic);
            read.then(|| props.lang.unwrap_or_else(|| "en-US".into()))
        })
    }

    pub(crate) fn texts(&self) -> Value {
        let document = &self.session.doc;
        let list: Vec<Value> = document
            .para_paths(StoryRef::Body)
            .into_iter()
            .filter_map(|path| {
                let paragraph = document.para(StoryRef::Body, &path)?;
                let letters = paragraph.text.chars().filter(|sign| sign.is_alphabetic());
                if letters.count() < LEAST {
                    return None;
                }
                let lang = self.tongue(paragraph)?;
                let spoken = self.speller.is_taught() && german(&lang);
                missing_dictionary(Some(&lang)).filter(|_| !spoken)?;
                let place = Pos::new(StoryRef::Body, path, 0);
                Some(json!({ "place": place, "text": paragraph.text, "lang": lang }))
            })
            .collect();
        json!({ "value": list, "requests": [] })
    }

    pub(crate) fn mend(&mut self, params: &Value) -> Result<Value, String> {
        let place: Pos = read(&params["place"])?;
        let old = params["old"].as_str().unwrap_or_default();
        let new = params["new"].as_str().unwrap_or_default();
        let first = params["start"].as_u64().unwrap_or_default();
        let first = usize::try_from(first).map_err(|error| error.to_string())?;
        let paragraph = self.session.doc.para_at(&place).ok_or("no paragraph")?;
        let start = byte(&paragraph.text, first);
        let rest = paragraph.text.get(start..).unwrap_or_default();
        if !rest.starts_with(old) {
            return Err("the text has changed".into());
        }
        let anchor = Pos {
            off: start,
            ..place.clone()
        };
        let focus = Pos {
            off: start + old.len(),
            ..place
        };
        self.run("select.range", &json!({ "anchor": anchor, "focus": focus }))?;
        if new.is_empty() {
            return self.run("text.delete", &json!({}));
        }
        let capitals = std::mem::take(&mut self.session.prefs.autocorrect.cap_sentences);
        let written = self.run("text.insert", &json!({ "text": new }));
        self.session.prefs.autocorrect.cap_sentences = capitals;
        written
    }
}
