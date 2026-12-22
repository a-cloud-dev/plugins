use std::collections::HashMap;

use super::cells::{expand_shared, parse_cell_element, position_of, value_is_empty};
use super::features::{Dxfs, read_conditional_formats};
use super::filters::read_auto_filter;
use super::refs::{col_id, parse_range, row_id};
use super::strings::SharedStrings;
use super::theme::Palette;
use super::validations::read_data_validations;
use crate::error::{OfficeError, Result};
use crate::limits::Limits;
use crate::model::{CellRef, ColInfo, Frozen, Merge, RowInfo, Sheet};
use crate::xml::{Element, Span, container, parse_xml};

pub struct SheetBase {
    pub part: String,
    pub xml: String,
    pub model: Sheet,
    pub row_spans: HashMap<String, Span>,
    pub groups: HashMap<String, Vec<String>>,
}

pub struct SheetHeader {
    pub id: String,
    pub name: String,
    pub state: String,
    pub part: String,
}

fn height_of(row: &Element) -> Option<f64> {
    row.attr("ht")?.parse().ok()
}

fn row_info(row: &Element) -> Option<RowInfo> {
    let info = RowInfo {
        height: height_of(row),
        hidden: (row.attr("hidden") == Some("1")).then_some(true),
        s: row
            .attr("s")
            .and_then(|s| s.parse().ok())
            .filter(|s| *s != 0 && row.attr("customFormat") == Some("1")),
    };
    (info != RowInfo::default()).then_some(info)
}

fn read_cols(root: &Element, model: &mut Sheet, max_cells: u32) {
    let Some(cols) = root.child("cols") else {
        return;
    };
    let mut limit = max_cells;
    for col in cols.elements() {
        let max: u32 = col.attr("max").and_then(|v| v.parse().ok()).unwrap_or(0);
        if max < 16000 {
            limit = limit.max(max);
        }
    }
    model.col_ids = (1..=limit).map(col_id).collect();
    for col in cols.elements() {
        let (Some(min), Some(max)) = (
            col.attr("min").and_then(|v| v.parse::<u32>().ok()),
            col.attr("max").and_then(|v| v.parse::<u32>().ok()),
        ) else {
            continue;
        };
        let info = ColInfo {
            width: col.attr("width").and_then(|v| v.parse().ok()),
            hidden: (col.attr("hidden") == Some("1")).then_some(true),
            s: col
                .attr("style")
                .and_then(|v| v.parse().ok())
                .filter(|s| *s != 0),
        };
        for position in min..=max.min(limit) {
            model.cols.insert(col_id(position), info.clone());
        }
    }
}

fn read_merges(root: &Element) -> Vec<Merge> {
    root.child("mergeCells")
        .into_iter()
        .flat_map(Element::elements)
        .filter_map(|merge| {
            let ((r1, c1), (r2, c2)) = parse_range(merge.attr("ref")?)?;
            Some(Merge {
                from: CellRef {
                    row: row_id(r1),
                    col: col_id(c1),
                },
                to: CellRef {
                    row: row_id(r2),
                    col: col_id(c2),
                },
            })
        })
        .collect()
}

fn read_view(root: &Element, model: &mut Sheet) {
    let Some(view) = root.child("sheetViews").and_then(|v| v.child("sheetView")) else {
        return;
    };
    model.show_grid = view.attr("showGridLines") != Some("0");
    if let Some(pane) = view
        .child("pane")
        .filter(|p| matches!(p.attr("state"), Some("frozen" | "frozenSplit")))
    {
        let get = |key: &str| {
            pane.attr(key)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0) as u32
        };
        model.frozen = Frozen {
            rows: get("ySplit"),
            cols: get("xSplit"),
        };
    }
}

fn top_elements(xml: &str, limits: &Limits) -> Result<Element> {
    let root_children = container(xml, &["worksheet"])?;
    let mut top = Element::new("worksheet");
    for span in &root_children.children {
        if matches!(
            crate::xml::local(&span.name),
            "sheetViews"
                | "cols"
                | "mergeCells"
                | "sheetFormatPr"
                | "sheetPr"
                | "autoFilter"
                | "conditionalFormatting"
                | "dataValidations"
        ) {
            top.push(parse_xml(span.slice(xml), limits)?);
        }
    }
    Ok(top)
}

fn format_number(top: &Element, key: &str, fallback: f64) -> f64 {
    top.child("sheetFormatPr")
        .and_then(|f| f.attr(key))
        .and_then(|v| v.parse().ok())
        .unwrap_or(fallback)
}

pub fn read_sheet(
    header: &SheetHeader,
    xml: String,
    strings: &SharedStrings,
    palette: &Palette,
    dxfs: &Dxfs,
    limits: &Limits,
) -> Result<SheetBase> {
    let top = top_elements(&xml, limits)?;
    let data = container(&xml, &["worksheet", "sheetData"])?;
    let mut model = Sheet {
        id: header.id.clone(),
        name: header.name.clone(),
        state: header.state.clone(),
        tab_color: top
            .child("sheetPr")
            .and_then(|p| p.child("tabColor"))
            .and_then(|c| palette.resolve(c)),
        row_ids: Vec::new(),
        col_ids: Vec::new(),
        cells: Default::default(),
        rows: Default::default(),
        cols: Default::default(),
        merges: read_merges(&top),
        frozen: Frozen::default(),
        show_grid: true,
        default_row_height: format_number(&top, "defaultRowHeight", 15.0),
        default_col_width: format_number(&top, "defaultColWidth", 8.43),
        auto_filter: read_auto_filter(&top),
        conditional_formats: read_conditional_formats(&top, dxfs),
        charts: Vec::new(),
        data_validations: read_data_validations(&top),
    };
    read_view(&top, &mut model);
    let mut base = SheetBase {
        part: header.part.clone(),
        xml,
        model,
        row_spans: HashMap::new(),
        groups: HashMap::new(),
    };
    let (max_row, max_col) = read_rows(&mut base, &data.children, strings, palette, limits)?;
    let (merge_rows, merge_cols) = merged_extent(&base.model);
    base.model.row_ids = (1..=max_row.max(merge_rows)).map(row_id).collect();
    read_cols(&top, &mut base.model, max_col.max(merge_cols));
    if base.model.col_ids.is_empty() {
        base.model.col_ids = (1..=max_col.max(merge_cols)).map(col_id).collect();
    }
    Ok(base)
}

fn merged_extent(model: &Sheet) -> (u32, u32) {
    let merge_rows = model
        .merges
        .iter()
        .filter_map(|m| m.to.row.strip_prefix('r')?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    let merge_cols = model
        .merges
        .iter()
        .filter_map(|m| m.to.col.strip_prefix('c')?.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    (merge_rows, merge_cols)
}

fn read_rows(
    base: &mut SheetBase,
    spans: &[Span],
    strings: &SharedStrings,
    palette: &Palette,
    limits: &Limits,
) -> Result<(u32, u32)> {
    let (mut max_row, mut max_col, mut last_row) = (0u32, 0u32, 0u32);
    let mut masters: HashMap<String, (String, u32, u32)> = HashMap::new();
    let mut children: Vec<(String, String, u32, u32)> = Vec::new();
    for span in spans {
        let row = parse_xml(span.slice(&base.xml), limits)?;
        let number = row
            .attr("r")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(last_row + 1);
        if number <= last_row || number > 1_048_576 {
            return Err(OfficeError::Package("rows are not in order".into()));
        }
        last_row = number;
        max_row = max_row.max(number);
        let id = row_id(number);
        if let Some(info) = row_info(&row) {
            base.model.rows.insert(id.clone(), info);
        }
        base.row_spans.insert(id.clone(), span.clone());
        let mut last_col = 0;
        for element in row.elements().filter(|e| e.local_name() == "c") {
            let (r, c) = position_of(element, last_col, number);
            last_col = c;
            max_col = max_col.max(c);
            let parsed = parse_cell_element(element, strings, palette, (r, c));
            let key = format!("{}:{}", id, col_id(c));
            if let Some(group) = &parsed.shared_group {
                base.groups
                    .entry(group.clone())
                    .or_default()
                    .push(key.clone());
                if let Some(text) = parsed.cell.f.as_ref().filter(|t| !t.is_empty()) {
                    masters.insert(group.clone(), (text.clone(), r, c));
                }
            }
            if let Some((group, row_n, col_n)) = parsed.pending_child {
                children.push((key.clone(), group, row_n, col_n));
            }
            if !value_is_empty(&parsed.cell) {
                base.model.cells.insert(key, parsed.cell);
            }
        }
    }
    for (key, group, row, column) in children {
        if let (Some(master), Some(cell)) = (masters.get(&group), base.model.cells.get_mut(&key)) {
            cell.f = Some(expand_shared(master, row, column));
        }
    }
    Ok((max_row, max_col))
}
