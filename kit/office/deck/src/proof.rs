use deckcraft_engine::model::{Paragraph, ShapeKind, walk};
use serde_json::{Value, json};

use crate::Editor;

pub const TEXTS: &str = "office.texts";
const LEAST: usize = 2;

fn entry(paragraph: &Paragraph, mut place: Value) -> Option<Value> {
    let text = paragraph.text();
    if text.chars().filter(|sign| sign.is_alphabetic()).count() < LEAST {
        return None;
    }
    let lang = paragraph
        .runs
        .iter()
        .find_map(|run| run.props.lang.as_deref());
    place["text"] = json!(text);
    place["lang"] = json!(lang);
    Some(place)
}

impl Editor {
    pub(crate) fn texts(&self) -> Value {
        let mut list = Vec::new();
        let slides = self.state().map(|state| state.doc.slides.as_slice());
        for (slide, held) in slides.unwrap_or_default().iter().enumerate() {
            walk(&held.shapes, &mut |shape, _| {
                let written = shape.text.iter().flat_map(|text| &text.paragraphs);
                list.extend(written.enumerate().filter_map(|(para, paragraph)| {
                    let place = json!({ "slide": slide, "shape": shape.id, "para": para });
                    entry(paragraph, place)
                }));
                let ShapeKind::Table(table) = &shape.kind else {
                    return;
                };
                for (row, cells) in table.rows.iter().enumerate() {
                    for (col, cell) in cells.cells.iter().enumerate() {
                        let written = cell.text.paragraphs.iter().enumerate();
                        list.extend(written.filter_map(|(para, paragraph)| {
                            let place = json!({ "slide": slide, "shape": shape.id, "row": row, "col": col, "para": para });
                            entry(paragraph, place)
                        }));
                    }
                }
            });
            let notes = held.notes.paragraphs.iter().enumerate();
            list.extend(notes.filter_map(|(para, paragraph)| {
                entry(
                    paragraph,
                    json!({ "slide": slide, "shape": null, "para": para }),
                )
            }));
        }
        Value::Array(list)
    }
}
