use acloud::serde_json::Value;

use super::Paper;
use crate::document::children;

const WIDTH: usize = 9298;
const EDGE: &str = "w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"D0D7DE\"";

#[derive(Clone, Copy, Default)]
struct Below {
    rows: usize,
    span: usize,
}

fn number(cell: &Value, name: &str) -> usize {
    let told = cell["attrs"][name].as_u64().unwrap_or(1);
    usize::try_from(told.clamp(1, 60)).unwrap_or(1)
}

fn shape(span: usize, merge: &str, fill: &str) -> String {
    let span = if span > 1 {
        format!("<w:gridSpan w:val=\"{span}\"/>")
    } else {
        String::new()
    };
    format!("<w:tcPr>{span}{merge}{fill}</w:tcPr>")
}

fn columns(table: &Value) -> usize {
    let mut below: Vec<usize> = Vec::new();
    let mut most = 1;
    for row in children(table) {
        let taken = below.iter().filter(|rows| **rows > 0).count();
        let own: usize = children(row)
            .iter()
            .map(|cell| number(cell, "colspan"))
            .sum();
        most = most.max(taken + own);
        below
            .iter_mut()
            .for_each(|rows| *rows = rows.saturating_sub(1));
        for cell in children(row) {
            let rows = number(cell, "rowspan") - 1;
            below.extend(vec![rows; number(cell, "colspan")]);
        }
    }
    most.min(200)
}

fn covered(below: &mut [Below], at: &mut usize) -> String {
    let mut out = String::new();
    while let Some(held) = below.get_mut(*at).filter(|held| held.rows > 0) {
        held.rows -= 1;
        *at += held.span;
        let shape = shape(held.span, "<w:vMerge/>", "");
        out.push_str(&format!("<w:tc>{shape}<w:p/></w:tc>"));
    }
    out
}

impl Paper {
    fn row(&mut self, row: &Value, below: &mut Vec<Below>) -> String {
        let is_head = row["attrs"]["header"] == true;
        let mut at = 0;
        let mut out = String::new();
        for cell in children(row) {
            out.push_str(&covered(below, &mut at));
            let (span, rows) = (number(cell, "colspan"), number(cell, "rowspan"));
            let merge = if rows > 1 {
                "<w:vMerge w:val=\"restart\"/>"
            } else {
                ""
            };
            let fill = if is_head {
                "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"F6F8FA\"/>"
            } else {
                ""
            };
            let inside = self.cell(cell);
            out.push_str(&format!(
                "<w:tc>{}{inside}</w:tc>",
                shape(span, merge, fill)
            ));
            if below.len() <= at {
                below.resize(at + 1, Below::default());
            }
            below[at] = Below {
                rows: rows - 1,
                span,
            };
            at += span;
        }
        out.push_str(&covered(below, &mut at));
        let head = if is_head {
            "<w:trPr><w:tblHeader/></w:trPr>"
        } else {
            ""
        };
        format!("<w:tr>{head}{out}</w:tr>")
    }

    pub fn table(&mut self, node: &Value) -> String {
        let count = columns(node);
        let grid = format!("<w:gridCol w:w=\"{}\"/>", WIDTH / count).repeat(count);
        let edges: String = ["top", "left", "bottom", "right", "insideH", "insideV"]
            .iter()
            .map(|side| format!("<w:{side} {EDGE}/>"))
            .collect();
        let mut below = Vec::new();
        let rows: String = children(node)
            .iter()
            .map(|row| self.row(row, &mut below))
            .collect();
        format!(
            "<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders>{edges}</w:tblBorders>{}</w:tblPr><w:tblGrid>{grid}</w:tblGrid>{rows}</w:tbl>{AFTER}",
            margins(80)
        )
    }

    pub fn panel(&mut self, node: &Value) -> String {
        let edge = match node["attrs"]["kind"].as_str().unwrap_or_default() {
            "success" => "1A7F37",
            "note" => "8250DF",
            "warning" => "BF8700",
            _ => "1A73E8",
        };
        let inside = self.cell(node);
        format!(
            "<w:tbl><w:tblPr><w:tblW w:w=\"5000\" w:type=\"pct\"/><w:tblBorders><w:left w:val=\"single\" w:sz=\"24\" w:space=\"0\" w:color=\"{edge}\"/></w:tblBorders>{}</w:tblPr><w:tblGrid><w:gridCol w:w=\"{WIDTH}\"/></w:tblGrid>\
             <w:tr><w:tc>{}{inside}</w:tc></w:tr></w:tbl>{AFTER}",
            margins(160),
            shape(
                1,
                "",
                "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"F6F8FA\"/>"
            )
        )
    }

    fn cell(&mut self, node: &Value) -> String {
        let inside = self.blocks(node);
        if inside.ends_with("</w:p>") && !inside.ends_with(AFTER) {
            inside
        } else {
            inside + "<w:p/>"
        }
    }
}

const AFTER: &str =
    "<w:p><w:pPr><w:spacing w:after=\"60\" w:line=\"120\" w:lineRule=\"exact\"/></w:pPr></w:p>";

fn margins(side: u16) -> String {
    format!(
        "<w:tblCellMar><w:top w:w=\"80\" w:type=\"dxa\"/><w:left w:w=\"{side}\" w:type=\"dxa\"/><w:bottom w:w=\"20\" w:type=\"dxa\"/><w:right w:w=\"{side}\" w:type=\"dxa\"/></w:tblCellMar>"
    )
}
