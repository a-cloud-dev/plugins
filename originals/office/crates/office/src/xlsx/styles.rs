use std::collections::BTreeMap;

use super::theme::Palette;
use crate::model::{BorderSide, CellAlign, CellBorder, CellFont, CellStyle};
use crate::xml::Element;

const BUILTIN: [(u32, &str); 28] = [
    (1, "0"),
    (2, "0.00"),
    (3, "#,##0"),
    (4, "#,##0.00"),
    (9, "0%"),
    (10, "0.00%"),
    (11, "0.00E+00"),
    (12, "# ?/?"),
    (13, "# ??/??"),
    (14, "mm-dd-yy"),
    (15, "d-mmm-yy"),
    (16, "d-mmm"),
    (17, "mmm-yy"),
    (18, "h:mm AM/PM"),
    (19, "h:mm:ss AM/PM"),
    (20, "h:mm"),
    (21, "h:mm:ss"),
    (22, "m/d/yy h:mm"),
    (37, "#,##0 ;(#,##0)"),
    (38, "#,##0 ;[Red](#,##0)"),
    (39, "#,##0.00;(#,##0.00)"),
    (40, "#,##0.00;[Red](#,##0.00)"),
    (45, "mm:ss"),
    (46, "[h]:mm:ss"),
    (47, "mmss.0"),
    (48, "##0.0E+0"),
    (49, "@"),
    (0, "General"),
];

fn flag(element: Option<&Element>) -> Option<bool> {
    let element = element?;
    Some(!matches!(element.attr("val"), Some("0" | "false")))
}

fn font_of(element: &Element, palette: &Palette) -> CellFont {
    CellFont {
        name: element
            .child("name")
            .and_then(|e| e.attr("val"))
            .map(str::to_owned),
        size: element
            .child("sz")
            .and_then(|e| e.attr("val"))
            .and_then(|v| v.parse().ok()),
        bold: flag(element.child("b")),
        italic: flag(element.child("i")),
        underline: element.child("u").map(|u| u.attr("val") != Some("none")),
        strike: flag(element.child("strike")),
        color: element.child("color").and_then(|c| palette.resolve(c)),
    }
}

fn fill_of(element: &Element, palette: &Palette) -> Option<String> {
    let pattern = element.child("patternFill")?;
    if pattern.attr("patternType") != Some("solid") {
        return None;
    }
    pattern.child("fgColor").and_then(|c| palette.resolve(c))
}

fn side_of(element: Option<&Element>, palette: &Palette) -> Option<BorderSide> {
    let element = element?;
    let style = element.attr("style")?;
    Some(BorderSide {
        style: style.to_owned(),
        color: element.child("color").and_then(|c| palette.resolve(c)),
    })
}

fn border_of(element: &Element, palette: &Palette) -> Option<CellBorder> {
    let border = CellBorder {
        top: side_of(element.child("top"), palette),
        right: side_of(
            element.child("right").or_else(|| element.child("end")),
            palette,
        ),
        bottom: side_of(element.child("bottom"), palette),
        left: side_of(
            element.child("left").or_else(|| element.child("start")),
            palette,
        ),
    };
    (border != CellBorder::default()).then_some(border)
}

fn align_of(element: &Element) -> Option<CellAlign> {
    let align = element.child("alignment")?;
    let value = CellAlign {
        horizontal: align.attr("horizontal").map(str::to_owned),
        vertical: align.attr("vertical").map(str::to_owned),
        wrap: align.attr("wrapText").map(|v| matches!(v, "1" | "true")),
        indent: align.attr("indent").and_then(|v| v.parse().ok()),
    };
    (value != CellAlign::default()).then_some(value)
}

pub fn read_styles(root: &Element, palette: &Palette) -> Vec<CellStyle> {
    let formats: BTreeMap<u32, String> = root
        .child("numFmts")
        .into_iter()
        .flat_map(Element::elements)
        .filter_map(|f| {
            Some((
                f.attr("numFmtId")?.parse().ok()?,
                f.attr("formatCode")?.to_owned(),
            ))
        })
        .collect();
    let list = |name: &str| -> Vec<&Element> {
        root.child(name)
            .map(|c| c.elements().collect())
            .unwrap_or_default()
    };
    let fonts = list("fonts");
    let fills = list("fills");
    let borders = list("borders");
    let xfs = list("cellXfs");
    fn pick<'a>(items: &[&'a Element], xf: &Element, key: &str) -> Option<&'a Element> {
        xf.attr(key)
            .and_then(|v| v.parse::<usize>().ok())
            .and_then(|i| items.get(i).copied())
    }
    xfs.iter()
        .map(|xf| {
            let id = xf
                .attr("numFmtId")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0);
            let code = formats
                .get(&id)
                .cloned()
                .or_else(|| {
                    BUILTIN
                        .iter()
                        .find(|(n, _)| *n == id)
                        .map(|(_, c)| (*c).to_owned())
                })
                .filter(|code| code != "General");
            CellStyle {
                num_fmt: code,
                font: pick(&fonts, xf, "fontId").map(|f| font_of(f, palette)),
                fill: pick(&fills, xf, "fillId").and_then(|f| fill_of(f, palette)),
                border: pick(&borders, xf, "borderId").and_then(|b| border_of(b, palette)),
                align: align_of(xf),
            }
        })
        .collect()
}
