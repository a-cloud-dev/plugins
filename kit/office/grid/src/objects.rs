use gridcraft_chart::{ApproxMeasure, Prim, render, resolve};
use gridcraft_engine::model::{Anchor, AnchorMode, Chart, Color, Shape, Sheet, Workbook};
use serde_json::{Value as Json, json};

use crate::described::{self, Kind};
use crate::equation;
use crate::language::Language;
use crate::window::{Lines, Painter};

fn frame(anchor: &Anchor, rows: &Lines, cols: &Lines) -> [f64; 4] {
    [
        cols.start(anchor.cell.col) + f64::from(anchor.dx),
        rows.start(anchor.cell.row) + f64::from(anchor.dy),
        f64::from(anchor.width),
        f64::from(anchor.height),
    ]
}

fn moves(mode: AnchorMode) -> &'static str {
    match mode {
        AnchorMode::MoveAndSize => "moveAndSize",
        AnchorMode::MoveOnly => "moveOnly",
        AnchorMode::Absolute => "absolute",
    }
}

pub(crate) fn list(painter: &Painter<'_>, rows: &Lines, cols: &Lines) -> Vec<Json> {
    let sheet = painter.sheet;
    let theme = &painter.wb.theme;
    let alt = |kind, id| described::told(painter.wb, sheet, kind, id);
    let charts = sheet.charts.iter().map(|chart| {
        json!({ "kind": "chart", "id": chart.id, "frame": frame(&chart.anchor, rows, cols), "moves": moves(chart.anchor.mode), "title": chart.title, "alt": alt(Kind::Chart, chart.id), "chart": facts(chart) })
    });
    let images = sheet.images.iter().map(|image| {
        json!({ "kind": "image", "id": image.id, "frame": frame(&image.anchor, rows, cols), "moves": moves(image.anchor.mode), "title": image.alt, "alt": alt(Kind::Image, image.id) })
    });
    let shapes = sheet.shapes.iter().map(|shape| {
        json!({
            "kind": "shape",
            "id": shape.id,
            "frame": frame(&shape.anchor, rows, cols),
            "moves": moves(shape.anchor.mode),
            "title": shape.text,
            "alt": alt(Kind::Shape, shape.id),
            "shape": shape.kind,
            "turn": shape.rotation,
            "math": equation::of(shape),
            "fill": painted(shape.fill, shape.format.no_fill, painter.wb),
            "line": painted(shape.line, shape.format.no_line, painter.wb),
            "width": shape.format.stroke_width_pt().unwrap_or(0.75),
            "text": text(shape, shape.format.text_color.and_then(|colour| colour.hex(theme))),
        })
    });
    charts.chain(images).chain(shapes).collect()
}

fn facts(chart: &Chart) -> Json {
    json!({
        "kind": format!("{:?}", chart.kind).to_lowercase(),
        "legend": format!("{:?}", chart.legend).to_lowercase(),
        "labels": chart.data_labels,
        "gridlines": chart.gridlines,
        "table": chart.data_table.is_some(),
        "x": chart.x_title,
        "y": chart.y_title,
        "source": chart.source,
    })
}

fn painted(colour: Color, off: bool, wb: &Workbook) -> Option<String> {
    if off { None } else { colour.hex(&wb.theme) }
}

fn text(shape: &Shape, colour: Option<String>) -> Json {
    let format = &shape.format;
    json!({
        "size": format.font_size.unwrap_or(11.0),
        "bold": format.bold,
        "italic": format.italic,
        "font": format.font,
        "color": colour,
        "align": format.align,
        "anchor": format.anchor,
    })
}

pub(crate) fn chart(
    wb: &Workbook,
    at: usize,
    chart: &Chart,
    size: [f32; 2],
    language: Language,
) -> Json {
    let data = resolve(wb, at, chart);
    let mut drawn = render(chart, &data, size[0], size[1], &ApproxMeasure);
    for part in &mut drawn {
        if let Prim::Text { text, .. } = part {
            let number = !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '%' | ' '));
            if number {
                *text = language.general(std::mem::take(text));
            }
        }
    }
    serde_json::to_value(drawn).unwrap_or_default()
}

pub(crate) fn picture(sheet: &Sheet, id: u32) -> Option<Vec<u8>> {
    let image = sheet.images.iter().find(|image| image.id == id)?;
    Some(image.data.as_ref().clone())
}
