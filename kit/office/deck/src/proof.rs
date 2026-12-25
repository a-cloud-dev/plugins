use std::collections::BTreeSet;
use std::sync::Arc;

use deckcraft_engine::geom::Point;
use deckcraft_engine::model::{Paragraph, ShapeId, ShapeKind, Slide, walk};
use deckcraft_engine::{DocState, TextSel};
use office_bridge::{Tongue, WAVES, read};
use serde_json::{Value, json};

use crate::Editor;
use crate::language::Language;
use crate::view::{covers, marked};

pub const TEXTS: &str = "office.texts";
const LEAST: usize = 2;

struct Written<'a> {
    shape: Option<ShapeId>,
    cell: Option<(usize, usize)>,
    para: usize,
    paragraph: &'a Paragraph,
}

pub(crate) struct Slip {
    place: Value,
    reach: TextSel,
    word: String,
    lang: String,
}

fn written(slide: &Slide) -> Vec<Written<'_>> {
    let mut list = Vec::new();
    walk(&slide.shapes, &mut |shape, _| {
        let own = shape.text.iter().flat_map(|text| &text.paragraphs);
        list.extend(own.enumerate().map(|(para, paragraph)| Written {
            shape: Some(shape.id),
            cell: None,
            para,
            paragraph,
        }));
        let ShapeKind::Table(table) = &shape.kind else {
            return;
        };
        for (row, cells) in table.rows.iter().enumerate() {
            for (col, cell) in cells.cells.iter().enumerate() {
                let held = cell.text.paragraphs.iter().enumerate();
                list.extend(held.map(|(para, paragraph)| Written {
                    shape: Some(shape.id),
                    cell: Some((row, col)),
                    para,
                    paragraph,
                }));
            }
        }
    });
    let notes = slide.notes.paragraphs.iter().enumerate();
    list.extend(notes.map(|(para, paragraph)| Written {
        shape: None,
        cell: None,
        para,
        paragraph,
    }));
    list
}

impl Written<'_> {
    fn place(&self, slide: usize) -> Value {
        let mut place = json!({ "slide": slide, "shape": self.shape, "para": self.para });
        if let Some((row, col)) = self.cell {
            place["row"] = json!(row);
            place["col"] = json!(col);
        }
        place
    }

    fn reach(&self, from: usize, to: usize) -> TextSel {
        TextSel {
            shape: self.shape.unwrap_or(ShapeId(0)),
            anchor: (self.para, from),
            caret: (self.para, to),
            cell: self.cell,
            notes: self.shape.is_none(),
            line_end: None,
        }
    }

    fn language(&self) -> Option<&str> {
        let mut runs = self.paragraph.runs.iter();
        runs.find_map(|run| run.props.lang.as_deref())
    }

    fn tongues(&self, usual: &str) -> Vec<Tongue> {
        let mut at = 0;
        let runs = self.paragraph.runs.iter();
        runs.map(|run| {
            let start = at;
            at += run.content().len();
            let lang = run.props.lang.as_deref().unwrap_or(usual);
            let read = run.props.no_proof != Some(true);
            (start..at, read.then(|| lang.to_owned()))
        })
        .collect()
    }
}

impl Editor {
    fn slides(&self) -> &[Arc<Slide>] {
        self.state()
            .map_or(&[], |state| state.doc.slides.as_slice())
    }

    pub(crate) fn usual(&self) -> &str {
        let named = self.slides().iter().flat_map(|slide| written(slide));
        let own = match self.language {
            Language::German => "de-DE",
            Language::English => "en-US",
        };
        named
            .flat_map(|held| &held.paragraph.runs)
            .find_map(|run| run.props.lang.as_deref())
            .unwrap_or(own)
    }

    pub fn wanted(&self) -> Vec<&'static str> {
        let usual = self.usual();
        let slides = self.slides();
        let langs = slides
            .iter()
            .flat_map(|slide| written(slide))
            .filter(|held| !held.paragraph.is_empty())
            .map(|held| held.language().unwrap_or(usual).to_owned())
            .collect::<BTreeSet<_>>();
        self.speller.wanted(langs.iter().map(String::as_str))
    }

    pub fn teach(&mut self, name: &str, list: &[u8]) -> Result<(), String> {
        self.speller.teach(name, list)
    }

    pub(crate) fn texts(&self) -> Value {
        let mut list = Vec::new();
        let usual = self.usual();
        for (slide, held) in self.slides().iter().enumerate() {
            for held in written(held) {
                let text = held.paragraph.text();
                let lang = held.language();
                let known = self.speller.knows(lang.unwrap_or(usual));
                let letters = text.chars().filter(|sign| sign.is_alphabetic()).count();
                if letters < LEAST || known {
                    continue;
                }
                let mut place = held.place(slide);
                place["text"] = json!(text);
                place["lang"] = json!(lang);
                list.push(place);
            }
        }
        Value::Array(list)
    }

    fn slips_on(&self, slide: usize) -> Vec<Slip> {
        let slides = self.slides();
        let held = slides.get(slide).map(|held| written(held));
        let usual = self.usual();
        let mut list = Vec::new();
        for held in held.unwrap_or_default() {
            let text = held.paragraph.text();
            let signs = |to: usize| text.get(..to).map_or(0, |before| before.chars().count());
            for (reach, lang) in self.speller.slips(&text, &held.tongues(usual)) {
                let word = text.get(reach.clone()).unwrap_or_default().to_owned();
                let (start, end) = (signs(reach.start), signs(reach.end));
                let mut place = held.place(slide);
                place["start"] = json!(start);
                place["word"] = json!(word);
                place["lang"] = json!(lang);
                list.push(Slip {
                    place,
                    reach: held.reach(start, end),
                    word,
                    lang,
                });
            }
        }
        list
    }

    pub(crate) fn slips(&self) -> Value {
        let all = (0..self.slides().len()).flat_map(|slide| self.slips_on(slide));
        all.map(|slip| slip.place).collect()
    }

    fn here(state: &DocState, slip: &Slip) -> bool {
        let at = state.selection.text.as_ref();
        at.is_some_and(|at| {
            let same = at.notes == slip.reach.notes && at.cell == slip.reach.cell;
            let shape = at.notes || at.shape == slip.reach.shape;
            same && shape && slip.reach.anchor <= at.caret && at.caret <= slip.reach.caret
        })
    }

    pub(crate) fn waves(&self) -> Value {
        let Some(state) = self.state() else {
            return json!([]);
        };
        let busy = self.is_typing();
        let slips = self.slips_on(state.selection.slide).into_iter();
        slips
            .filter(|slip| !slip.reach.notes && !(busy && Self::here(state, slip)))
            .flat_map(|slip| marked(state, &slip.reach))
            .collect()
    }

    fn slip_near(&self, params: &Value) -> Value {
        let at: Option<(f64, f64)> = read(&params["at"]).ok();
        let slip = self.state().and_then(|state| {
            let mut slips = self.slips_on(state.selection.slide).into_iter();
            slips.find(|slip| match at {
                Some((x, y)) => covers(state, &slip.reach, Point::new(x, y)),
                None => Self::here(state, slip),
            })
        });
        slip.map_or(Value::Null, |slip| {
            let mut place = slip.place;
            place["suggestions"] = json!(self.speller.guesses(&slip.word, &slip.lang));
            place
        })
    }

    pub(crate) fn proofed(&mut self, id: &str, params: &Value) -> Option<Value> {
        match id {
            TEXTS => Some(self.texts()),
            WAVES => Some(self.waves()),
            office_bridge::SLIPS => Some(self.slips()),
            office_bridge::NEAR => Some(self.slip_near(params)),
            _ => self.speller.told(id, params),
        }
    }
}
