use gridcraft_engine::math::{Face, Glyph, Item, MathList, Path, PathCmd, layout};
use gridcraft_engine::model::{Shape, ShapeKind};
use serde_json::{Value, json};

fn family(face: Face) -> &'static str {
    match face {
        Face::Sans | Face::SansBold | Face::SansItalic => "sans",
        Face::Mono => "mono",
        Face::Large(_) => "large",
        Face::Roman | Face::Italic | Face::Bold | Face::BoldItalic => "serif",
    }
}

fn glyph(glyph: &Glyph) -> Value {
    json!({
        "kind": "glyph",
        "at": [glyph.x, glyph.y],
        "size": glyph.size,
        "text": glyph.ch,
        "box": [glyph.width, glyph.height, glyph.depth],
        "family": family(glyph.face),
        "bold": glyph.face.is_bold(),
        "italic": glyph.face.is_italic(),
        "colour": glyph.color,
    })
}

fn outline(path: &Path) -> String {
    path.commands
        .iter()
        .map(|command| match *command {
            PathCmd::MoveTo(x, y) => format!("M{x} {y}"),
            PathCmd::LineTo(x, y) => format!("L{x} {y}"),
            PathCmd::QuadTo(a, b, x, y) => format!("Q{a} {b} {x} {y}"),
            PathCmd::CubicTo(a, b, c, d, x, y) => format!("C{a} {b} {c} {d} {x} {y}"),
            PathCmd::Close => "Z".to_owned(),
        })
        .collect()
}

fn drawn(list: &MathList) -> Value {
    let items: Vec<Value> = list
        .items
        .iter()
        .map(|item| match item {
            Item::Glyph(part) => glyph(part),
            Item::Rule(rule) => json!({
                "kind": "rule",
                "at": [rule.x, rule.y],
                "size": [rule.width, rule.height],
                "colour": rule.color,
            }),
            Item::Path(path) => json!({
                "kind": "path",
                "at": [path.x, path.y],
                "outline": outline(path),
                "filled": path.fill,
                "colour": path.color,
            }),
        })
        .collect();
    json!({ "size": [list.width, list.total_height()], "items": items })
}

pub(crate) fn of(shape: &Shape) -> Option<Value> {
    if shape.kind != ShapeKind::Equation {
        return None;
    }
    shape.math.get(&shape.text).and_then(Result::ok).map(drawn)
}

pub fn tried(latex: &str) -> Value {
    match layout(latex) {
        Ok(list) => drawn(&list),
        Err(error) => json!({ "error": error.message, "position": error.char_pos(latex) }),
    }
}
