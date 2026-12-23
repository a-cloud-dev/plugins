use serde_json::{Value, json};
use wordcraft_engine::doc::{CharProps, ParaProps, Style, StyleKind, StyleSheet, TextColor};

use crate::Editor;

pub const STYLES: &str = "surface.styles";

fn colour(colour: TextColor) -> Option<String> {
    match colour {
        TextColor::Auto => None,
        TextColor::Rgb(rgb) => Some(format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2)),
    }
}

fn described(sheet: &StyleSheet, style: &Style) -> Value {
    let whole = style.kind == StyleKind::Paragraph;
    let own = CharProps {
        style: (style.kind == StyleKind::Character).then(|| style.id.clone()),
        ..CharProps::default()
    };
    let look = sheet.resolve_char(whole.then_some(style.id.as_str()), &own);
    let lines = sheet.resolve_para(&ParaProps {
        style: whole.then(|| style.id.clone()),
        ..ParaProps::default()
    });
    json!({
        "id": style.id,
        "name": style.name,
        "kind": style.kind,
        "quick": style.quick,
        "hidden": style.hidden,
        "builtin": style.builtin,
        "next": style.next,
        "look": {
            "font": look.font,
            "size": look.size,
            "bold": look.bold,
            "italic": look.italic,
            "underline": look.underline,
            "color": colour(look.color),
            "caps": look.caps,
            "smallCaps": look.small_caps,
        },
        "lines": {
            "align": lines.align,
            "before": lines.space_before,
            "after": lines.space_after,
            "lineSpacing": lines.line_spacing,
        },
    })
}

impl Editor {
    pub(crate) fn styles(&self) -> Value {
        let sheet = &self.session.doc.styles;
        let list: Vec<Value> = sheet
            .styles
            .iter()
            .filter(|style| style.kind != StyleKind::Numbering)
            .map(|style| described(sheet, style))
            .collect();
        json!({ "value": list, "requests": [] })
    }
}
