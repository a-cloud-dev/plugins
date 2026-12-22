use serde_json::Value;

use super::borders::patch_borders;
use super::ctx::Ctx;
use super::emit::emit_blocks;
use super::nodes::{attr, attr_f64, attr_str, children};
use crate::error::Result;
use crate::model::DocNode;
use crate::xml::{Element, Node};

pub fn emit_table(node: &DocNode, ctx: &mut Ctx) -> Result<Element> {
    let id = attr_str(node, "id").unwrap_or_default().to_owned();
    let base = ctx.base.elements.get(&id).cloned();
    let base_node = ctx.base.nodes.get(&id).cloned();
    let mut table = Element::new("w:tbl");
    let widths = widths_of(node);
    match &base {
        Some(base)
            if attr(node, "widths") == base_node.as_ref().and_then(|b| attr(b, "widths")) =>
        {
            table.attrs = base.attrs.clone();
            table.children = base
                .children
                .iter()
                .filter(|n| is_named(n, &["tblPr", "tblGrid"]))
                .cloned()
                .collect();
        }
        _ => {
            table.push(
                base.as_ref()
                    .and_then(|b| b.child("tblPr").cloned())
                    .unwrap_or_else(default_properties),
            );
            table.push(grid(&widths));
        }
    }
    if let Some(properties) = table.child_mut("tblPr") {
        patch_borders(
            properties,
            "tblBorders",
            attr(node, "borders"),
            base_node.as_ref().and_then(|b| attr(b, "borders")),
            &[
                "tblStyle",
                "tblpPr",
                "tblOverlap",
                "bidiVisual",
                "tblStyleRowBandSize",
                "tblStyleColBandSize",
                "tblW",
                "jc",
                "tblCellSpacing",
                "tblInd",
            ],
        );
    }
    let spans = |table: &DocNode| {
        children(table)
            .iter()
            .flat_map(children)
            .any(|c| attr_f64(c, "rowspan").unwrap_or(1.0) > 1.0)
    };
    let shortcut = !spans(node) && !base_node.as_ref().is_some_and(spans);
    let mut occupied: Vec<Occupied> = Vec::new();
    for row in children(node) {
        table.push(emit_row(row, &widths, &mut occupied, shortcut, ctx)?);
    }
    Ok(table)
}

struct Occupied {
    start: u32,
    span: u32,
    left: u32,
    id: String,
    offset: u32,
    width: f64,
}

fn continuation(occupant: &mut Occupied, ctx: &Ctx) -> Element {
    occupant.left -= 1;
    let key = format!("{}.v{}", occupant.id, occupant.offset);
    occupant.offset += 1;
    if let Some(original) = ctx.base.elements.get(&key) {
        return original.clone();
    }
    let mut cell = Element::new("w:tc");
    let mut properties = Element::new("w:tcPr");
    let mut width = Element::new("w:tcW");
    width.set_attr(
        "w:w",
        &format!("{}", (occupant.width * 20.0).round() as i64),
    );
    width.set_attr("w:type", "dxa");
    properties.push(width);
    if occupant.span > 1 {
        let mut grid_span = Element::new("w:gridSpan");
        grid_span.set_attr("w:val", &occupant.span.to_string());
        properties.push(grid_span);
    }
    properties.push(Element::new("w:vMerge"));
    cell.push(properties);
    cell.push(Element::new("w:p"));
    cell
}

fn flush(occupied: &mut Vec<Occupied>, cursor: &mut u32, row: &mut Element, ctx: &Ctx) {
    while let Some(index) = occupied
        .iter()
        .position(|o| o.start == *cursor && o.left > 0)
    {
        row.push(continuation(&mut occupied[index], ctx));
        *cursor += occupied[index].span;
    }
    occupied.retain(|o| o.left > 0);
}

fn is_named(node: &Node, names: &[&str]) -> bool {
    matches!(node, Node::Element(e) if names.contains(&e.local_name()))
}

fn widths_of(node: &DocNode) -> Vec<f64> {
    attr(node, "widths")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

fn default_properties() -> Element {
    let mut properties = Element::new("w:tblPr");
    let mut width = Element::new("w:tblW");
    width.set_attr("w:w", "0");
    width.set_attr("w:type", "auto");
    properties.push(width);
    let mut borders = Element::new("w:tblBorders");
    for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
        let mut border = Element::new(&format!("w:{side}"));
        border.set_attr("w:val", "single");
        border.set_attr("w:sz", "4");
        border.set_attr("w:space", "0");
        border.set_attr("w:color", "auto");
        borders.push(border);
    }
    properties.push(borders);
    properties
}

fn grid(widths: &[f64]) -> Element {
    let mut grid = Element::new("w:tblGrid");
    for width in widths {
        let mut column = Element::new("w:gridCol");
        column.set_attr("w:w", &format!("{}", (width * 20.0).round() as i64));
        grid.push(column);
    }
    grid
}

fn emit_row(
    row: &DocNode,
    widths: &[f64],
    occupied: &mut Vec<Occupied>,
    shortcut: bool,
    ctx: &mut Ctx,
) -> Result<Element> {
    let id = attr_str(row, "id").unwrap_or_default().to_owned();
    let base = ctx.base.elements.get(&id).cloned();
    let base_node = ctx.base.nodes.get(&id).cloned();
    if shortcut
        && !ctx.fresh
        && base_node.as_ref() == Some(row)
        && let Some(raw) = base.clone()
    {
        return Ok(raw);
    }
    let mut element = Element::new("w:tr");
    let mut properties = Element::new("w:trPr");
    if let Some(base) = &base {
        element.attrs = base.attrs.clone();
        if let Some(existing) = base.child("trPr") {
            properties = existing.clone();
        }
    }
    patch_row_properties(row, base_node.as_ref(), &mut properties);
    if !properties.children.is_empty() {
        element.push(properties);
    }
    let mut cursor = 0u32;
    let mut started: Vec<Occupied> = Vec::new();
    for cell in children(row) {
        flush(occupied, &mut cursor, &mut element, ctx);
        let span = attr_f64(cell, "colspan").unwrap_or(1.0).max(1.0) as u32;
        let rowspan = attr_f64(cell, "rowspan").unwrap_or(1.0).max(1.0) as u32;
        let width: f64 = widths
            .iter()
            .skip(cursor as usize)
            .take(span as usize)
            .sum();
        element.push(emit_cell(cell, widths, cursor as usize, ctx)?);
        if rowspan > 1 {
            let id = attr_str(cell, "id").unwrap_or_default().to_owned();
            started.push(Occupied {
                start: cursor,
                span,
                left: rowspan - 1,
                id,
                offset: 1,
                width,
            });
        }
        cursor += span;
    }
    flush(occupied, &mut cursor, &mut element, ctx);
    occupied.extend(started);
    Ok(element)
}

fn patch_row_properties(row: &DocNode, base: Option<&DocNode>, properties: &mut Element) {
    if base.is_none_or(|b| attr(b, "header") != attr(row, "header")) {
        properties.remove_child("tblHeader");
        if attr(row, "header").and_then(Value::as_bool) == Some(true) {
            properties.push(Element::new("w:tblHeader"));
        }
    }
    if base.is_none_or(|b| attr_f64(b, "height") != attr_f64(row, "height")) {
        properties.remove_child("trHeight");
        if let Some(height) = attr_f64(row, "height") {
            let mut element = Element::new("w:trHeight");
            element.set_attr("w:val", &format!("{}", (height * 20.0).round() as i64));
            properties.push(element);
        }
    }
}

fn emit_cell(cell: &DocNode, widths: &[f64], start: usize, ctx: &mut Ctx) -> Result<Element> {
    let id = attr_str(cell, "id").unwrap_or_default().to_owned();
    let base = ctx.base.elements.get(&id).cloned();
    let base_node = ctx.base.nodes.get(&id).cloned();
    let span = attr_f64(cell, "colspan").unwrap_or(1.0).max(1.0) as usize;
    let mut element = Element::new("w:tc");
    let mut properties = Element::new("w:tcPr");
    if let Some(base) = &base {
        element.attrs = base.attrs.clone();
        if let Some(existing) = base.child("tcPr") {
            properties = existing.clone();
        }
    } else {
        let width: f64 = widths.iter().skip(start).take(span).sum();
        let mut tcw = Element::new("w:tcW");
        tcw.set_attr("w:w", &format!("{}", (width * 20.0).round() as i64));
        tcw.set_attr("w:type", if width > 0.0 { "dxa" } else { "auto" });
        properties.push(tcw);
    }
    patch_cell_properties(cell, base_node.as_ref(), &mut properties);
    element.push(properties);
    let mut blocks = emit_blocks(children(cell), ctx)?;
    if blocks.last().is_none_or(|last| last.local_name() != "p") {
        blocks.push(Element::new("w:p"));
    }
    for block in blocks {
        element.push(block);
    }
    Ok(element)
}

fn patch_cell_properties(cell: &DocNode, base: Option<&DocNode>, properties: &mut Element) {
    if base.is_none_or(|b| attr(b, "colspan") != attr(cell, "colspan")) {
        properties.remove_child("gridSpan");
        let span = attr_f64(cell, "colspan").unwrap_or(1.0) as i64;
        if span > 1 {
            let mut element = Element::new("w:gridSpan");
            element.set_attr("w:val", &span.to_string());
            insert_after(properties, element, &["cnfStyle", "tcW"]);
        }
    }
    if base.is_none_or(|b| attr(b, "rowspan") != attr(cell, "rowspan")) {
        properties.remove_child("vMerge");
        if attr_f64(cell, "rowspan").unwrap_or(1.0) > 1.0 {
            let mut element = Element::new("w:vMerge");
            element.set_attr("w:val", "restart");
            insert_after(
                properties,
                element,
                &["cnfStyle", "tcW", "gridSpan", "hMerge"],
            );
        }
    }
    patch_borders(
        properties,
        "tcBorders",
        attr(cell, "borders"),
        base.and_then(|b| attr(b, "borders")),
        &["cnfStyle", "tcW", "gridSpan", "hMerge", "vMerge"],
    );
    patch_cell_appearance(cell, base, properties);
}

fn patch_cell_appearance(cell: &DocNode, base: Option<&DocNode>, properties: &mut Element) {
    if base.is_none_or(|b| attr(b, "background") != attr(cell, "background")) {
        properties.remove_child("shd");
        if let Some(color) = attr_str(cell, "background") {
            let mut element = Element::new("w:shd");
            element.set_attr("w:val", "clear");
            element.set_attr("w:color", "auto");
            element.set_attr("w:fill", color.trim_start_matches('#'));
            insert_after(
                properties,
                element,
                &[
                    "cnfStyle",
                    "tcW",
                    "gridSpan",
                    "hMerge",
                    "vMerge",
                    "tcBorders",
                ],
            );
        }
    }
    if base.is_none_or(|b| attr(b, "vAlign") != attr(cell, "vAlign")) {
        properties.remove_child("vAlign");
        if let Some(align) = attr_str(cell, "vAlign") {
            let mut element = Element::new("w:vAlign");
            element.set_attr("w:val", align);
            insert_after(
                properties,
                element,
                &[
                    "cnfStyle",
                    "tcW",
                    "gridSpan",
                    "hMerge",
                    "vMerge",
                    "tcBorders",
                    "shd",
                    "noWrap",
                    "tcMar",
                    "textDirection",
                    "tcFitText",
                ],
            );
        }
    }
}

fn insert_after(properties: &mut Element, element: Element, before: &[&str]) {
    let at = properties
        .children
        .iter()
        .rposition(|node| is_named(node, before))
        .map_or(0, |index| index + 1);
    properties.children.insert(at, Node::Element(element));
}
