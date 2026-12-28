use gridcraft_chart::{ApproxMeasure, Prim, render, render_sparkline_vector, resolve};
use gridcraft_engine::calc;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::model::{Anchor, AnchorMode, Chart, Color, Shape, Sheet, Workbook};
use serde_json::{Value as Json, json};

use crate::equation;
use crate::language::Language;
use crate::lists::tiles;
use crate::window::{Lines, Painter};

const MOST_POINTS: usize = 10_000;
const SPARK: [u8; 3] = [0x15, 0x60, 0x82];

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
    let charts = sheet.charts.iter().map(|chart| {
        json!({ "kind": "chart", "id": chart.id, "frame": frame(&chart.anchor, rows, cols), "moves": moves(chart.anchor.mode), "title": chart.title, "chart": facts(chart) })
    });
    let images = sheet.images.iter().map(|image| {
        json!({ "kind": "image", "id": image.id, "frame": frame(&image.anchor, rows, cols), "moves": moves(image.anchor.mode), "title": image.alt })
    });
    let shapes = sheet.shapes.iter().map(|shape| {
        json!({
            "kind": "shape",
            "id": shape.id,
            "frame": frame(&shape.anchor, rows, cols),
            "moves": moves(shape.anchor.mode),
            "title": shape.text,
            "shape": shape.kind,
            "turn": shape.rotation,
            "math": equation::of(shape),
            "fill": painted(shape.fill, shape.format.no_fill, painter.wb),
            "line": painted(shape.line, shape.format.no_line, painter.wb),
            "width": shape.format.stroke_width_pt().unwrap_or(0.75),
            "text": text(shape, shape.format.text_color.and_then(|colour| colour.hex(theme))),
        })
    });
    let slicers = sheet.slicers.iter().map(|slicer| {
        json!({ "kind": "slicer", "id": slicer.id, "frame": frame(&slicer.anchor, rows, cols), "moves": moves(slicer.anchor.mode), "title": slicer.caption, "columns": slicer.columns, "tiles": tiles(painter.wb, painter.at, slicer, painter.language) })
    });
    charts.chain(images).chain(shapes).chain(slicers).collect()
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

pub(crate) fn sparkline(painter: &Painter<'_>, cell: CellRef, width: f32) -> Option<Json> {
    let line = painter
        .sheet
        .sparklines
        .iter()
        .find(|line| line.cell == cell)?;
    let values: Vec<Option<f64>> =
        match calc::evaluate(painter.wb, painter.at, line.cell, &line.source) {
            Value::Array(values) => values.iter().take(MOST_POINTS).map(Value::as_f64).collect(),
            value => vec![value.as_f64()],
        };
    let [r, g, b] = line.color.resolve(&painter.wb.theme).unwrap_or(SPARK);
    let height = painter.sheet.row_height(cell.row);
    let drawn = render_sparkline_vector(
        line.kind,
        &values,
        [r, g, b, 255],
        line.markers,
        width,
        height,
    );
    serde_json::to_value(drawn).ok()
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
