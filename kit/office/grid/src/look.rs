use std::collections::HashMap;

use gridcraft_engine::cf::{CfCache, CfLook};
use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::{
    BorderLine, BorderStyle, Color, PatternType, Sheet, Style, StyleId, Theme, Underline, Workbook,
};
use gridcraft_engine::tables::table_cell_shown_style;
use serde_json::{Value as Json, json};

pub(crate) struct Look {
    pub style: Style,
    pub fill: Option<[u8; 3]>,
    pub rule: Option<CfLook>,
    pub own: Option<StyleId>,
}

pub(crate) fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub(crate) fn look(
    wb: &Workbook,
    at: usize,
    sheet: &Sheet,
    cell: CellRef,
    cf: &mut CfCache,
) -> Look {
    let id = sheet.style_id(cell);
    let mut style = wb.styles.get(id).clone();
    let table = sheet.table_at(cell);
    if let Some(table) = table {
        let edges = cf.table_edges(sheet, table);
        style = table_cell_shown_style(wb, at, table, edges, cell);
    }
    let rule = cf.look(wb, at, cell);
    if let Some(found) = rule.as_ref().and_then(|rule| rule.style.as_ref()) {
        lay_over(&mut style, found);
    }
    let scale = rule.as_ref().and_then(|rule| rule.scale_fill);
    let fill = scale.or_else(|| filled(&style, &wb.theme));
    let own = (table.is_none() && rule.is_none()).then_some(id);
    Look {
        style,
        fill,
        rule,
        own,
    }
}

fn lay_over(style: &mut Style, rule: &Style) {
    if rule.fill.pattern != PatternType::None {
        style.fill = rule.fill;
    }
    if rule.font.color != Color::Auto {
        style.font.color = rule.font.color;
    }
    style.font.bold |= rule.font.bold;
    style.font.italic |= rule.font.italic;
    style.font.strike |= rule.font.strike;
    if rule.font.underline != Underline::None {
        style.font.underline = rule.font.underline;
    }
    if rule.num_fmt.as_str() != "General" {
        style.num_fmt = rule.num_fmt.clone();
    }
    let (to, from) = (&mut style.borders, &rule.borders);
    for (line, over) in [
        (&mut to.left, from.left),
        (&mut to.right, from.right),
        (&mut to.top, from.top),
        (&mut to.bottom, from.bottom),
    ] {
        if !over.is_none() {
            *line = over;
        }
    }
}

fn filled(style: &Style, theme: &Theme) -> Option<[u8; 3]> {
    match style.fill.pattern {
        PatternType::None => None,
        PatternType::Solid => style.fill.fg.resolve(theme),
        _ => {
            let front = style.fill.fg.resolve(theme).unwrap_or([0, 0, 0]);
            let back = style.fill.bg.resolve(theme).unwrap_or([255, 255, 255]);
            let mixed = |at: usize| ((u16::from(front[at]) + u16::from(back[at]) * 3) / 4) as u8;
            Some([mixed(0), mixed(1), mixed(2)])
        }
    }
}

fn line(border: BorderLine, theme: &Theme) -> Json {
    if border.is_none() {
        return Json::Null;
    }
    let kind = match border.style {
        BorderStyle::Double => "double",
        BorderStyle::Dotted | BorderStyle::Hair => "dotted",
        BorderStyle::Dashed | BorderStyle::MediumDashed => "dashed",
        BorderStyle::Thin | BorderStyle::Medium | BorderStyle::Thick => "solid",
        _ => "dashdot",
    };
    let colour = border.color.hex(theme).unwrap_or_else(|| "#000000".into());
    json!([kind, border.style.width(), colour])
}

pub(crate) fn described(style: &Style, fill: Option<[u8; 3]>, theme: &Theme) -> Json {
    let (font, align, borders) = (&style.font, &style.align, &style.borders);
    let lines = [
        borders.left,
        borders.right,
        borders.top,
        borders.bottom,
        borders.diag_down,
        borders.diag_up,
    ];
    let lined = lines.iter().any(|border| !border.is_none());
    json!({
        "font": font.name,
        "size": font.size,
        "bold": font.bold,
        "italic": font.italic,
        "underline": font.underline,
        "strike": font.strike,
        "vert": font.vert,
        "color": font.color.hex(theme),
        "fill": fill.map(hex),
        "borders": lined.then(|| lines.map(|border| line(border, theme))),
        "h": align.h,
        "v": align.v,
        "wrap": align.wrap,
        "shrink": align.shrink,
        "indent": align.indent,
        "rotation": align.rotation,
        "format": style.num_fmt.as_str(),
    })
}

#[derive(Default)]
pub(crate) struct Styles {
    known: HashMap<String, usize>,
    list: Vec<Json>,
    plain: HashMap<StyleId, usize>,
}

impl Styles {
    pub fn add(&mut self, style: Json) -> usize {
        let key = style.to_string();
        if let Some(at) = self.known.get(&key) {
            return *at;
        }
        self.list.push(style);
        self.known.insert(key, self.list.len() - 1);
        self.list.len() - 1
    }

    pub fn of(&mut self, look: &Look, colour: Option<[u8; 3]>, theme: &Theme) -> usize {
        let own = look.own.filter(|_| colour.is_none());
        if let Some(at) = own.and_then(|id| self.plain.get(&id)) {
            return *at;
        }
        let mut style = described(&look.style, look.fill, theme);
        if let Some(colour) = colour {
            style["color"] = Json::from(hex(colour));
        }
        let at = self.add(style);
        if let Some(id) = own {
            self.plain.insert(id, at);
        }
        at
    }

    pub fn list(self) -> Vec<Json> {
        self.list
    }
}
