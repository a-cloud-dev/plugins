use serde_json::{Value, json};

use super::refs::{parse_cell, shift_formula};
use super::strings::{SharedStrings, plain_text, rich_runs};
use super::theme::Palette;
use crate::model::Cell;
use crate::xml::Element;

pub struct ParsedCell {
    pub cell: Cell,
    pub shared_group: Option<String>,
    pub pending_child: Option<(String, u32, u32)>,
}

pub fn number_value(text: &str) -> Value {
    match text.trim().parse::<f64>() {
        Ok(number) if number.is_finite() => json!(number),
        _ => Value::String(text.to_owned()),
    }
}

pub fn parse_cell_element(
    element: &Element,
    strings: &SharedStrings,
    palette: &Palette,
    position: (u32, u32),
) -> ParsedCell {
    let mut cell = Cell::default();
    let kind = element.attr("t").unwrap_or("n");
    let raw = element.child("v").map(Element::text);
    match kind {
        "s" => {
            let entry = raw
                .and_then(|v| v.trim().parse::<usize>().ok())
                .and_then(|i| strings.entries.get(i));
            if let Some(entry) = entry {
                cell.v = Some(Value::String(entry.text.clone()));
                cell.rich = entry.rich.clone();
            }
        }
        "str" | "d" => cell.v = raw.map(Value::String),
        "b" => cell.v = raw.map(|v| Value::Bool(v.trim() == "1" || v.trim() == "true")),
        "e" => cell.e = raw,
        "inlineStr" => {
            if let Some(inline) = element.child("is") {
                cell.v = Some(Value::String(plain_text(inline)));
                cell.rich = rich_runs(inline, palette);
            }
        }
        _ => {
            cell.v = raw
                .filter(|v| !v.trim().is_empty())
                .map(|v| number_value(&v))
        }
    }
    let mut shared_group = None;
    let mut pending_child = None;
    if let Some(formula) = element.child("f") {
        let text = formula.text();
        if formula.attr("t") == Some("shared") {
            let group = formula.attr("si").unwrap_or_default().to_owned();
            if text.is_empty() {
                cell.f = Some(String::new());
                pending_child = Some((group.clone(), position.0, position.1));
            } else {
                cell.f = Some(text);
            }
            shared_group = Some(group);
        } else {
            cell.f = Some(text);
        }
    }
    cell.s = element
        .attr("s")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|s| *s != 0);
    ParsedCell {
        cell,
        shared_group,
        pending_child,
    }
}

pub fn expand_shared(master: &(String, u32, u32), row: u32, column: u32) -> String {
    shift_formula(
        &master.0,
        i64::from(row) - i64::from(master.1),
        i64::from(column) - i64::from(master.2),
    )
}

pub fn position_of(element: &Element, last_column: u32, row: u32) -> (u32, u32) {
    element
        .attr("r")
        .and_then(parse_cell)
        .unwrap_or((row, last_column + 1))
}

pub fn value_is_empty(cell: &Cell) -> bool {
    cell.v.is_none()
        && cell.e.is_none()
        && cell.f.is_none()
        && cell.s.is_none()
        && cell.rich.is_none()
}
