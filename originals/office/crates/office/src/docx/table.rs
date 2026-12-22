use serde_json::json;

use super::block::import_blocks;
use super::borders::read_borders;
use super::ctx::Ctx;
use super::nodes::{attrs_of, set, with_attrs};
use crate::model::DocNode;
use crate::xml::Element;

fn twips(value: Option<&str>) -> Option<f64> {
    value?.parse::<i64>().ok().map(|v| v as f64 / 20.0)
}

#[derive(Clone, Copy, PartialEq)]
enum Merge {
    None,
    Restart,
    Continue,
}

fn merge_of(cell: &Element) -> Merge {
    match cell.child("tcPr").and_then(|p| p.child("vMerge")) {
        None => Merge::None,
        Some(v) if v.attr("val") == Some("restart") => Merge::Restart,
        Some(_) => Merge::Continue,
    }
}

fn span_of(cell: &Element) -> u32 {
    cell.child("tcPr")
        .and_then(|p| p.child("gridSpan"))
        .and_then(|g| g.attr("val"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
}

struct Layout {
    starts: Vec<Vec<u32>>,
    rowspans: Vec<Vec<u32>>,
}

fn layout_of(rows: &[&Element]) -> Option<Layout> {
    let mut starts = Vec::new();
    for row in rows {
        if row
            .child("trPr")
            .is_some_and(|p| p.child("gridBefore").is_some() || p.child("gridAfter").is_some())
        {
            return None;
        }
        let mut cursor = 0;
        let mut row_starts = Vec::new();
        for cell in row.elements().filter(|e| e.local_name() == "tc") {
            row_starts.push(cursor);
            cursor += span_of(cell);
        }
        starts.push(row_starts);
    }
    let mut rowspans: Vec<Vec<u32>> = rows
        .iter()
        .map(|r| vec![1; r.elements().filter(|e| e.local_name() == "tc").count()])
        .collect();
    for (r, row) in rows.iter().enumerate() {
        let cells: Vec<&Element> = row.elements().filter(|e| e.local_name() == "tc").collect();
        for (c, cell) in cells.iter().enumerate() {
            if merge_of(cell) != Merge::Restart {
                continue;
            }
            let mut below = r + 1;
            while let Some(next) = rows.get(below) {
                let found = next
                    .elements()
                    .filter(|e| e.local_name() == "tc")
                    .enumerate()
                    .find(|(i, _)| starts[below][*i] == starts[r][c]);
                match found {
                    Some((_, cell_below))
                        if merge_of(cell_below) == Merge::Continue
                            && span_of(cell_below) == span_of(cell) =>
                    {
                        rowspans[r][c] += 1;
                        below += 1;
                    }
                    _ => break,
                }
            }
        }
    }
    Some(Layout { starts, rowspans })
}

pub fn import_table(table: &Element, id: &str, ctx: &mut Ctx) -> Option<DocNode> {
    let mut attrs = attrs_of(&[("id", json!(id))]);
    if let Some(style) = table
        .child("tblPr")
        .and_then(|p| p.child("tblStyle"))
        .and_then(|s| s.attr("val"))
    {
        set(&mut attrs, "styleId", json!(style));
    }
    let Some(grid) = table.child("tblGrid") else {
        ctx.why = "table without a grid".to_owned();
        return None;
    };
    let widths: Vec<f64> = grid
        .elements()
        .filter_map(|col| twips(col.attr("w")))
        .collect();
    set(&mut attrs, "widths", json!(widths));
    if let Some(borders) = read_borders(table.child("tblPr").and_then(|p| p.child("tblBorders"))) {
        set(&mut attrs, "borders", borders);
    }
    let mut raw_rows = Vec::new();
    for element in table.elements() {
        match element.local_name() {
            "tblPr" | "tblGrid" => {}
            "tr" => raw_rows.push(element),
            other => {
                ctx.why = format!("table child {other}");
                return None;
            }
        }
    }
    let Some(layout) = layout_of(&raw_rows) else {
        ctx.why = "table rows with gridBefore or gridAfter".to_owned();
        return None;
    };
    let mut rows = Vec::new();
    for (index, row) in raw_rows.iter().enumerate() {
        let rowspans = &layout.rowspans[index];
        rows.push(import_row(
            row,
            &format!("{id}.r{}", index + 1),
            rowspans,
            &raw_rows[index + 1..],
            &layout.starts[index],
            ctx,
        )?);
    }
    let mut node = with_attrs("table", attrs);
    node.content = Some(rows);
    Some(node)
}

fn import_row(
    row: &Element,
    id: &str,
    rowspans: &[u32],
    below: &[&Element],
    starts: &[u32],
    ctx: &mut Ctx,
) -> Option<DocNode> {
    let mut attrs = attrs_of(&[("id", json!(id))]);
    if let Some(properties) = row.child("trPr") {
        if properties.child("tblHeader").is_some() {
            set(&mut attrs, "header", json!(true));
        }
        if let Some(height) = properties
            .child("trHeight")
            .and_then(|h| twips(h.attr("val")))
        {
            set(&mut attrs, "height", json!(height));
        }
    }
    let mut cells = Vec::new();
    for (index, element) in row
        .elements()
        .filter(|e| e.local_name() == "tc")
        .enumerate()
    {
        let cell_id = format!("{id}.c{}", index + 1);
        match merge_of(element) {
            Merge::Continue => continue,
            _ => cells.push(import_cell(
                element,
                &cell_id,
                rowspans[index],
                below,
                starts[index],
                ctx,
            )?),
        }
    }
    for element in row.elements() {
        if !matches!(element.local_name(), "trPr" | "tc") {
            ctx.why = format!("table row child {}", element.local_name());
            return None;
        }
    }
    let mut node = with_attrs("tableRow", attrs);
    node.content = Some(cells);
    ctx.base.elements.insert(id.to_owned(), row.clone());
    ctx.base.nodes.insert(id.to_owned(), node.clone());
    Some(node)
}

fn import_cell(
    cell: &Element,
    id: &str,
    rowspan: u32,
    below: &[&Element],
    start: u32,
    ctx: &mut Ctx,
) -> Option<DocNode> {
    let mut attrs = attrs_of(&[
        ("id", json!(id)),
        ("colspan", json!(1)),
        ("rowspan", json!(rowspan)),
    ]);
    if let Some(properties) = cell.child("tcPr") {
        if properties.child("hMerge").is_some() {
            ctx.why = "horizontally merged cell".to_owned();
            return None;
        }
        if let Some(span) = properties
            .child("gridSpan")
            .and_then(|g| g.attr("val"))
            .and_then(|v| v.parse::<u32>().ok())
        {
            set(&mut attrs, "colspan", json!(span));
        }
        if let Some(borders) = read_borders(properties.child("tcBorders")) {
            set(&mut attrs, "borders", borders);
        }
        if let Some(fill) = properties
            .child("shd")
            .and_then(|s| s.attr("fill"))
            .filter(|f| *f != "auto")
        {
            set(&mut attrs, "background", json!(format!("#{fill}")));
        }
        if let Some(align) = properties.child("vAlign").and_then(|v| v.attr("val")) {
            set(&mut attrs, "vAlign", json!(align));
        }
    }
    for offset in 1..rowspan as usize {
        let row = below.get(offset - 1)?;
        let mut cursor = 0;
        for continuation in row.elements().filter(|e| e.local_name() == "tc") {
            if cursor == start {
                ctx.base
                    .elements
                    .insert(format!("{id}.v{offset}"), continuation.clone());
            }
            cursor += span_of(continuation);
        }
    }
    let blocks: Vec<&Element> = cell
        .elements()
        .filter(|e| e.local_name() != "tcPr")
        .collect();
    let content = import_blocks(&blocks, id, ctx);
    let mut node = with_attrs("tableCell", attrs);
    node.content = Some(content);
    ctx.base.elements.insert(id.to_owned(), cell.clone());
    ctx.base.nodes.insert(id.to_owned(), node.clone());
    Some(node)
}
