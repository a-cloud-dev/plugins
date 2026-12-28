use std::sync::Arc;

use deckcraft_engine::model::text::RunKind;
use deckcraft_engine::model::{Presentation, Shape, ShapeKind, Slide, TextBody};
use deckcraft_engine::render::RenderOpts;
use deckcraft_text::datetime::{DateTime, field_text, is_date_field};
use serde_json::Value;

use crate::Editor;

const DATED: [&str; 2] = ["insert.dateTime", "design.headerFooter"];

type Written<'a> = dyn FnMut(&str, &mut String, &mut Option<String>) + 'a;

fn now() -> Option<DateTime> {
    let Some([year, month, day, hour, minute, second]) = office_bridge::now() else {
        return DateTime::now_local();
    };
    let year = i32::try_from(year).ok()?;
    Some(DateTime::new(year, month, day, hour, minute, second))
}

pub fn today() -> RenderOpts<'static> {
    RenderOpts {
        now: now(),
        ..RenderOpts::default()
    }
}

fn text(body: &mut TextBody, each: &mut Written) {
    let runs = body.paragraphs.iter_mut().flat_map(|one| &mut one.runs);
    for run in runs {
        if let RunKind::Field { field } = &run.kind
            && is_date_field(field)
        {
            each(field, &mut run.text, &mut run.props.lang);
        }
    }
}

fn shapes(all: &mut [Shape], each: &mut Written) {
    for shape in all {
        if let Some(body) = &mut shape.text {
            text(body, each);
        }
        match &mut shape.kind {
            ShapeKind::Table(table) => {
                let cells = table.rows.iter_mut().flat_map(|row| &mut row.cells);
                cells.for_each(|cell| text(&mut cell.text, each));
            }
            ShapeKind::Group { children, .. } => shapes(children, each),
            _ => {}
        }
    }
}

fn holds_date(slide: &Slide) -> bool {
    let mut held = false;
    let mut copy = slide.shapes.clone();
    shapes(&mut copy, &mut |_, _, _| held = true);
    held
}

fn dates(document: &mut Presentation, each: &mut Written) {
    let dated = |slide: &&mut Arc<Slide>| holds_date(slide);
    for slide in document.slides.iter_mut().filter(dated) {
        shapes(&mut Arc::make_mut(slide).shapes, each);
    }
}

pub fn dated(document: &Presentation) -> Presentation {
    let mut document = document.clone();
    let now = now();
    dates(&mut document, &mut |kind, text, lang| {
        let shown = now.and_then(|now| field_text(kind, lang.as_deref(), now));
        if let Some(shown) = shown {
            *text = shown;
        }
    });
    document
}

impl Editor {
    pub(crate) fn date_shown(&mut self, id: &str, params: &Value) -> Result<(), String> {
        let shown = params["shown"].as_str().filter(|_| DATED.contains(&id));
        let Some(shown) = shown else { return Ok(()) };
        let spoken = params["spoken"].as_str();
        let done = self.session.edit(|document, _| {
            dates(document, &mut |_, text, lang| {
                if text.is_empty() {
                    shown.clone_into(text);
                    *lang = spoken.map(str::to_owned);
                }
            });
            Ok(())
        });
        done.map_err(|error| error.to_string())
    }
}
