use std::borrow::Cow;
use std::sync::Arc;

use deckcraft_engine::model::chart::{Chart, ChartType};
use deckcraft_engine::model::{ColorRef, Fill, Presentation, SchemeSlot, Shape, ShapeKind, Slide};
use serde_json::{Value, json};

use crate::Editor;

const ONE_COLOUR: &str = "monochrome1";
const FEWEST: usize = 2;
const DARKER: i32 = 60_000;
const WHOLE: i32 = 100_000;
const STEP: i32 = 12_000;
const ROUND: usize = 5;

fn tone(place: usize) -> Option<Fill> {
    let turned = match place {
        0 => json!([]),
        1 => json!([{ "op": "shade", "val": DARKER }]),
        2 => json!([{ "op": "tint", "val": DARKER }]),
        _ => json!([{ "op": "lumMod", "val": WHOLE - i32::try_from(place % ROUND).ok()? * STEP }]),
    };
    let mut color = ColorRef::scheme(SchemeSlot::Accent1);
    color.mods = serde_json::from_value(turned).ok()?;
    Some(Fill::Solid { color })
}

fn by_point(chart: &Chart) -> bool {
    let round = matches!(chart.kind, ChartType::Pie | ChartType::Doughnut);
    round || chart.vary_colors && chart.series.len() == 1
}

fn charts(shapes: &mut [Shape], each: &mut dyn FnMut(&mut Chart)) {
    for shape in shapes {
        match &mut shape.kind {
            ShapeKind::Chart(chart) => each(chart),
            ShapeKind::Group { children, .. } => charts(children, each),
            _ => {}
        }
    }
}

fn every(document: &mut Presentation, each: &mut dyn FnMut(&mut Chart)) {
    let holds = |slide: &&mut Arc<Slide>| has_chart(&slide.shapes, |_| true);
    for slide in document.slides.iter_mut().filter(holds) {
        charts(&mut Arc::make_mut(slide).shapes, each);
    }
}

fn has_chart(shapes: &[Shape], fits: fn(&Chart) -> bool) -> bool {
    shapes.iter().any(|shape| match &shape.kind {
        ShapeKind::Chart(chart) => fits(chart),
        ShapeKind::Group { children, .. } => has_chart(children, fits),
        _ => false,
    })
}

fn spell(chart: &mut Chart) {
    if chart.palette != ONE_COLOUR {
        return;
    }
    let by_point = by_point(chart);
    for (place, series) in chart.series.iter_mut().enumerate() {
        if by_point {
            let named = |at: &usize| !series.point_fills.iter().any(|(held, _)| held == at);
            let bare: Vec<_> = (0..series.values.len()).filter(named).collect();
            let fills = bare.into_iter().filter_map(|at| Some((at, tone(at)?)));
            series.point_fills.extend(fills);
        } else if series.fill.is_none() {
            series.fill = tone(place);
        }
    }
}

fn plain(chart: &mut Chart) {
    for series in &mut chart.series {
        series.fill = None;
        series.point_fills.clear();
    }
}

fn recognise(chart: &mut Chart) {
    let is_tone =
        |(place, fill): (usize, Option<&Fill>)| fill.is_some() && fill == tone(place).as_ref();
    let toned = match (&chart.series[..], by_point(chart)) {
        ([series], true) => {
            let fills = &series.point_fills;
            fills.len() >= FEWEST.max(series.values.len())
                && fills.iter().all(|(at, fill)| is_tone((*at, Some(fill))))
        }
        (all, false) => {
            let fills = all.iter().map(|series| series.fill.as_ref());
            all.len() >= FEWEST && fills.enumerate().all(is_tone)
        }
        _ => false,
    };
    if toned {
        plain(chart);
        chart.palette = ONE_COLOUR.into();
    }
}

pub fn spelled(document: &Presentation) -> Cow<'_, Presentation> {
    let mut slides = document.slides.iter();
    if !slides.any(|slide| has_chart(&slide.shapes, |chart| chart.palette == ONE_COLOUR)) {
        return Cow::Borrowed(document);
    }
    let mut document = document.clone();
    every(&mut document, &mut spell);
    Cow::Owned(document)
}

pub fn recognised(mut document: Presentation) -> Presentation {
    every(&mut document, &mut recognise);
    document
}

impl Editor {
    pub(crate) fn repainted(&mut self, params: &Value) -> Result<(), String> {
        let id = match params["id"].as_u64() {
            Some(id) => Some(id),
            None => self
                .state()
                .and_then(|state| state.selection.shapes.first())
                .map(|id| u64::from(id.0)),
        };
        let done = self.session.edit(|document, selection| {
            let slide = document.slides.get_mut(selection.slide);
            let shapes = slide
                .map(|slide| &mut Arc::make_mut(slide).shapes[..])
                .unwrap_or_default();
            let chosen = shapes
                .iter_mut()
                .filter(|shape| Some(u64::from(shape.id.0)) == id);
            for shape in chosen {
                if let ShapeKind::Chart(chart) = &mut shape.kind {
                    plain(chart);
                }
            }
            Ok(())
        });
        done.map_err(|error| error.to_string())
    }
}
