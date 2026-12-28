use std::sync::Arc;

use office_bridge::german;
use serde_json::{Value, json};
use wordcraft_engine::doc::{Block, Blocks, CharProps, Document, InlineObject, Paragraph, Pos};

use crate::Editor;

const PAGE_NUMBER: &str = "insert.pageNumber";
const COVER: &str = "insert.coverPage";
const FIGURES: &str = "references.tableOfFigures";
const REFERENCE: &str = "insert.crossReference";
const QUICK: &str = "table.quick";
const BREAK: char = '\u{000C}';
const ENGLISH: [&str; 2] = ["Page ", " of "];
const GERMAN: [&str; 2] = ["Seite ", " von "];
const LABELS: &[(&str, &str)] = &[
    ("Figure", "Abbildung"),
    ("Table", "Tabelle"),
    ("Equation", "Formel"),
];
const MONTHS: [(&str, &str); 12] = [
    ("January", "Januar"),
    ("February", "Februar"),
    ("March", "März"),
    ("April", "April"),
    ("May", "Mai"),
    ("June", "Juni"),
    ("July", "Juli"),
    ("August", "August"),
    ("September", "September"),
    ("October", "Oktober"),
    ("November", "November"),
    ("December", "Dezember"),
];

fn counts(paragraph: &Paragraph, [first, second]: [&str; 2]) -> bool {
    paragraph.text == format!("{first}\u{FFFC}{second}\u{FFFC}")
        && matches!(paragraph.objects.as_slice(), [
            InlineObject::Field { instr: page, .. },
            InlineObject::Field { instr: pages, .. },
        ] if page == "PAGE" && pages == "NUMPAGES")
}

fn put(paragraph: &mut Paragraph, from: usize, old: &str, new: &str) {
    let plain = CharProps::default();
    if paragraph.delete(from, from + old.len()).is_ok() {
        let _ = paragraph.insert_text(from, new, &plain);
    }
}

fn turned(blocks: &mut Blocks, from: [&str; 2], to: [&str; 2]) -> bool {
    let mut any = false;
    for block in blocks {
        if !block.as_para().is_some_and(|one| counts(one, from)) {
            continue;
        }
        if let Block::Para(paragraph) = Arc::make_mut(block) {
            let second = from[0].len() + '\u{FFFC}'.len_utf8();
            put(paragraph, second, from[1], to[1]);
            put(paragraph, 0, from[0], to[0]);
            any = true;
        }
    }
    any
}

fn page_words(document: &mut Document, from: [&str; 2], to: [&str; 2]) -> bool {
    let parts = document.parts.values_mut();
    let turned = parts.map(|part| turned(&mut part.blocks, from, to));
    turned.filter(|any| *any).count() > 0
}

fn german_date(date: &str) -> Option<String> {
    let (month, rest) = date.split_once(' ')?;
    let (day, year) = rest.split_once(", ")?;
    let (_, month) = MONTHS.iter().find(|(english, _)| *english == month)?;
    Some(format!("{day}. {month} {year}"))
}

fn date_of_cover(document: &mut Document) {
    let cover = document
        .body
        .iter_mut()
        .find(|block| block.as_para().is_some_and(|one| one.text.ends_with(BREAK)));
    let Some(Block::Para(paragraph)) = cover.map(Arc::make_mut) else {
        return;
    };
    let date = paragraph.text.trim_end_matches(BREAK).to_owned();
    if let Some(german) = german_date(&date) {
        put(paragraph, 0, &date, &german);
    }
}

fn captioned(document: &Document, label: &str) -> bool {
    let bodies = document.parts.values().map(|part| &part.blocks);
    let mut blocks = bodies.chain([&document.body]).flatten();
    blocks.any(|block| {
        block.as_para().is_some_and(|paragraph| {
            paragraph.objects.iter().any(|object| {
                matches!(object, InlineObject::Field { instr, .. }
                    if instr.split_whitespace().take(2).eq(["SEQ", label]))
            })
        })
    })
}

impl Editor {
    fn writes_german(&self) -> bool {
        let look = self
            .session
            .doc
            .styles
            .resolve_char(None, &CharProps::default());
        german(look.lang.as_deref().unwrap_or_default())
    }

    pub(crate) fn before_words(&mut self, id: &str, params: &Value) -> Option<Value> {
        if id == PAGE_NUMBER && self.paged {
            page_words(&mut self.session.doc, GERMAN, ENGLISH);
        }
        let label = params["label"].as_str().filter(|_| id == FIGURES)?;
        let (_, own) = LABELS.iter().find(|(english, _)| *english == label)?;
        let document = &self.session.doc;
        if captioned(document, label) || !captioned(document, own) {
            return None;
        }
        let mut params = params.clone();
        params["label"] = json!(own);
        Some(params)
    }

    fn place_of_reference(&mut self) {
        let german = self.writes_german();
        let Pos { story, path, off } = self.session.sel.focus.clone();
        let Some(at) = off.checked_sub('\u{FFFC}'.len_utf8()) else {
            return;
        };
        let Ok(paragraph) = self.session.doc.para_mut(story, &path) else {
            return;
        };
        if let Some(InlineObject::Field { instr, result, .. }) = paragraph.object_at_mut(at) {
            instr.push_str(" \\p");
            match result.as_str() {
                "above" if german => "oben".clone_into(result),
                "below" if german => "unten".clone_into(result),
                _ => {}
            }
            paragraph.touch();
        }
    }

    pub(crate) fn after_words(
        &mut self,
        id: &str,
        params: &Value,
        answer: Option<&Value>,
        mark: u64,
    ) {
        if id == REFERENCE && answer.is_some() && params["show"] == "aboveBelow" {
            self.place_of_reference();
        }
        if id == PAGE_NUMBER && answer.is_some() && self.writes_german() {
            self.paged |= page_words(&mut self.session.doc, ENGLISH, GERMAN);
        } else if self.paged && matches!(id, PAGE_NUMBER | "edit.undo" | "edit.redo") {
            page_words(&mut self.session.doc, ENGLISH, GERMAN);
        }
        if id == PAGE_NUMBER
            && params["position"] != "current"
            && let Some(answer) = answer
        {
            let words = if self.writes_german() {
                GERMAN
            } else {
                ENGLISH
            };
            self.number_as_asked(answer, params, words, mark);
        }
        if id == QUICK && answer.is_some() && self.writes_german() {
            self.german_table(params);
        }
        if id == COVER && self.writes_german() {
            date_of_cover(&mut self.session.doc);
        }
    }
}
