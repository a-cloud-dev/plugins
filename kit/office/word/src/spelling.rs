use std::collections::BTreeSet;

use office_bridge::{LEARN, Tongue, WAVES, list_of, read};
use serde_json::{Value, json};
use wordcraft_engine::Selection;
use wordcraft_engine::doc::{Paragraph, Path, Pos, StoryRef};
use wordcraft_engine::layout::para::proof_text;
use wordcraft_engine::layout::{Page, Placed};
use wordcraft_engine::proof::{add_word, remove_word, user_dictionary};

use crate::Editor;
use crate::quotes::INSERT;

pub const OWN: &[&str] = &[
    "review.suggestions",
    "review.applySuggestion",
    "review.ignoreAll",
    "review.spelling",
];
const TYPED: &[&str] = &[INSERT, "text.backspace"];

type Slip = (Pos, Pos, String);

fn stories(page: &Page) -> BTreeSet<(StoryRef, Path)> {
    [&page.items, &page.header, &page.footer]
        .into_iter()
        .flatten()
        .filter_map(|item| match item {
            Placed::Lines { story, path, .. } => Some((*story, path.clone())),
            _ => None,
        })
        .collect()
}

fn answered(value: Value) -> Value {
    json!({ "value": value, "requests": [] })
}

impl Editor {
    fn tongues(&self, paragraph: &Paragraph) -> Vec<Tongue> {
        let style = paragraph.props.style.as_deref();
        let styles = &self.session.doc.styles;
        paragraph
            .run_ranges()
            .map(|(range, own)| {
                let props = styles.resolve_char_in(style, None, own);
                let read = !props.no_proof && !props.hidden && props.link.is_none();
                (
                    range,
                    props.lang.filter(|lang| read && list_of(lang).is_some()),
                )
            })
            .collect()
    }

    pub fn wanted(&self) -> Vec<&'static str> {
        let document = &self.session.doc;
        let parts = document.parts.keys().map(|id| StoryRef::Part(*id));
        let mut langs = BTreeSet::new();
        for story in std::iter::once(StoryRef::Body).chain(parts) {
            for path in document.para_paths(story) {
                let written = document.para(story, &path);
                if let Some(paragraph) = written.filter(|held| !held.text.is_empty()) {
                    langs.extend(self.tongues(paragraph).into_iter().filter_map(|run| run.1));
                }
            }
        }
        self.speller.wanted(langs.iter().map(String::as_str))
    }

    pub fn teach(&mut self, name: &str, list: &[u8]) -> Result<(), String> {
        self.speller.teach(name, list)
    }

    pub(crate) fn slips(&self, story: StoryRef, path: &Path) -> Vec<Slip> {
        let Some(paragraph) = self.session.doc.para(story, path) else {
            return Vec::new();
        };
        let runs = self.tongues(paragraph);
        let text = proof_text(paragraph);
        let at = |off| Pos {
            story,
            path: path.clone(),
            off,
        };
        let slips = self.speller.slips(&text, &runs).into_iter();
        slips
            .map(|(place, lang)| (at(place.start), at(place.end), lang))
            .collect()
    }

    pub(crate) fn typed(&mut self, id: &str, before: u64, focus: &Pos) {
        let still = self.session.rev() == before && self.session.sel.focus == *focus;
        self.typing = TYPED.contains(&id) || (self.typing && still);
    }

    pub(crate) fn proofed(&mut self, id: &str, params: &Value) -> Option<Value> {
        if id == WAVES {
            return Some(answered(self.waves(params)));
        }
        let value = self.speller.told(id, params)?;
        if id == LEARN {
            for word in user_dictionary() {
                remove_word(&word);
            }
            let words = read::<Vec<String>>(&params["words"]).unwrap_or_default();
            words.iter().for_each(|word| add_word(word));
            self.session.relayout();
        }
        Some(answered(value))
    }

    fn waves(&mut self, params: &Value) -> Value {
        if !self.speller.has_lists() || !self.session.view.proofing {
            return json!([]);
        }
        let layout = self.laid();
        let session = &self.session;
        let number = |name: &str| usize::try_from(params[name].as_u64().unwrap_or_default());
        let (Ok(first), Ok(last)) = (number("first"), number("last")) else {
            return json!([]);
        };
        let at = &session.sel.focus;
        let busy = |from: &Pos, to: &Pos| self.typing && from <= at && at <= to;
        let mut boxes = Vec::new();
        for (page, held) in layout.pages.iter().enumerate().take(last + 1).skip(first) {
            for (story, path) in stories(held) {
                for (from, to, _) in self.slips(story, &path) {
                    if busy(&from, &to) {
                        continue;
                    }
                    let marks = layout.selection_rects(&session.doc, &from, &to, page);
                    let here = marks.into_iter().filter(|(number, _)| *number == page);
                    boxes.extend(
                        here.map(|(_, area)| json!([page, area.x, area.y, area.w, area.h])),
                    );
                }
            }
        }
        Value::Array(boxes)
    }

    fn slip_at(&self, at: &Pos) -> Option<Slip> {
        let mut slips = self.slips(at.story, &at.path).into_iter();
        slips.find(|(from, to, _)| from.off <= at.off && at.off <= to.off)
    }

    fn written(&self, (from, to, _): &Slip) -> String {
        let paragraph = self.session.doc.para_at(from);
        let word = paragraph.and_then(|held| held.text.get(from.off..to.off));
        word.unwrap_or_default().to_owned()
    }

    fn told(&self, slip: &Slip) -> Value {
        let word = self.written(slip);
        let guesses = self.speller.guesses(&word, &slip.2);
        json!({
            "text": word, "kind": "spelling", "suggestions": guesses, "lang": slip.2,
            "start": slip.0, "end": slip.1,
        })
    }

    fn choose(&mut self, slip: &Slip) {
        self.session.sel = Selection {
            anchor: slip.0.clone(),
            focus: slip.1.clone(),
        };
    }

    fn next_slip(&self, whole: bool) -> Option<Slip> {
        let caret = self.session.sel.ordered().1;
        let paths = self.session.doc.para_paths(caret.story);
        let first = paths.iter().position(|path| *path == caret.path);
        let later = |slip: &Slip| whole || slip.0.path != caret.path || slip.0.off >= caret.off;
        paths
            .iter()
            .skip(if whole { 0 } else { first.unwrap_or_default() })
            .find_map(|path| self.slips(caret.story, path).into_iter().find(later))
    }

    fn checked(&mut self) -> Result<Value, String> {
        for whole in [false, true] {
            if let Some(slip) = self.next_slip(whole) {
                self.choose(&slip);
                return Ok(self.told(&slip));
            }
            if whole {
                break;
            }
            let found = self.session.run("review.spelling", &json!({}));
            let found = found.map_err(|error| error.to_string())?;
            if found["done"] != true {
                return Ok(found);
            }
        }
        Ok(json!({ "done": true }))
    }

    pub(crate) fn spelled(&mut self, id: &str, params: &Value) -> Option<Result<Value, String>> {
        if !self.speller.has_lists() {
            return None;
        }
        if id == "review.spelling" {
            return Some(self.checked());
        }
        let at = read::<Pos>(&params["pos"]).unwrap_or_else(|_| self.session.sel.focus.clone());
        let slip = self.slip_at(&at);
        if id == "review.suggestions" {
            return slip.map(|slip| Ok(self.told(&slip)));
        }
        if id == "review.applySuggestion" {
            self.choose(&slip?);
            return None;
        }
        let given = params["word"].as_str().map(ToOwned::to_owned);
        let word = given.or_else(|| slip.map(|slip| self.written(&slip)))?;
        self.speller.ignore(word);
        None
    }
}
