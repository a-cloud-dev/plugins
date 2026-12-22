use serde_json::{Value, json};

use super::image::EMU_PER_POINT;
use crate::xml::{Element, Node};

const SIDES: [(&str, &str); 4] = [
    ("top", "distT"),
    ("right", "distR"),
    ("bottom", "distB"),
    ("left", "distL"),
];

fn margin_of(container: &Element) -> Value {
    let mut out = serde_json::Map::new();
    for (key, attribute) in SIDES {
        let emu = container
            .attr(attribute)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        out.insert(key.to_owned(), json!(emu / EMU_PER_POINT));
    }
    Value::Object(out)
}

pub fn read_layout(container: &Element) -> Option<(String, Value)> {
    let margin = margin_of(container);
    if container.local_name() == "inline" {
        return Some(("inline".to_owned(), margin));
    }
    if container.attr("behindDoc") == Some("1") {
        return None;
    }
    if container.child("wrapTopAndBottom").is_some() {
        return Some(("break".to_owned(), margin));
    }
    container.child("wrapSquare")?;
    let align = container.child("positionH")?.child("align")?.text();
    match align.as_str() {
        "left" => Some(("left".to_owned(), margin)),
        "right" => Some(("right".to_owned(), margin)),
        _ => None,
    }
}

fn leaf(name: &str, attrs: &[(&str, &str)], text: Option<&str>) -> Element {
    let mut element = Element::new(name);
    for (key, value) in attrs {
        element.set_attr(key, value);
    }
    if let Some(text) = text {
        element.children.push(Node::Text(text.to_owned()));
    }
    element
}

fn anchor_from(inline: &Element, wrap: &str) -> Element {
    let mut anchor = Element::new("wp:anchor");
    for (key, value) in [
        ("distT", "0"),
        ("distB", "0"),
        ("distL", "114300"),
        ("distR", "114300"),
        ("simplePos", "0"),
        ("relativeHeight", "251658240"),
        ("behindDoc", "0"),
        ("locked", "0"),
        ("layoutInCell", "1"),
        ("allowOverlap", "1"),
    ] {
        anchor.set_attr(key, value);
    }
    anchor.push(leaf("wp:simplePos", &[("x", "0"), ("y", "0")], None));
    let align = match wrap {
        "left" => "left",
        "right" => "right",
        _ => "center",
    };
    let mut horizontal = leaf("wp:positionH", &[("relativeFrom", "column")], None);
    horizontal.push(leaf("wp:align", &[], Some(align)));
    anchor.push(horizontal);
    let mut vertical = leaf("wp:positionV", &[("relativeFrom", "paragraph")], None);
    vertical.push(leaf("wp:posOffset", &[], Some("0")));
    anchor.push(vertical);
    for name in ["extent", "effectExtent"] {
        if let Some(found) = inline.child(name) {
            anchor.push(found.clone());
        }
    }
    if anchor.child("effectExtent").is_none() {
        anchor.push(leaf(
            "wp:effectExtent",
            &[("l", "0"), ("t", "0"), ("r", "0"), ("b", "0")],
            None,
        ));
    }
    if wrap == "break" {
        anchor.push(leaf("wp:wrapTopAndBottom", &[], None));
    } else {
        anchor.push(leaf("wp:wrapSquare", &[("wrapText", "bothSides")], None));
    }
    for name in ["docPr", "cNvGraphicFramePr", "graphic"] {
        if let Some(found) = inline.child(name) {
            anchor.push(found.clone());
        }
    }
    anchor
}

fn inline_from(anchor: &Element) -> Element {
    let mut inline = Element::new("wp:inline");
    for (key, value) in [
        ("distT", "0"),
        ("distB", "0"),
        ("distL", "0"),
        ("distR", "0"),
    ] {
        inline.set_attr(key, value);
    }
    for name in [
        "extent",
        "effectExtent",
        "docPr",
        "cNvGraphicFramePr",
        "graphic",
    ] {
        if let Some(found) = anchor.child(name) {
            inline.push(found.clone());
        }
    }
    inline
}

fn set_margin(container: &mut Element, margin: &Value) {
    for (key, attribute) in SIDES {
        if let Some(points) = margin.get(key).and_then(Value::as_f64) {
            container.set_attr(
                attribute,
                &format!("{}", (points * EMU_PER_POINT).round() as i64),
            );
        }
    }
}

pub fn apply_layout(run: &mut Element, wrap: &str, margin: Option<&Value>) {
    for node in &mut run.children {
        let Node::Element(drawing) = node else {
            continue;
        };
        if drawing.local_name() != "drawing" {
            continue;
        }
        for slot in &mut drawing.children {
            let Node::Element(container) = slot else {
                continue;
            };
            let current = read_layout(container).map(|(w, _)| w);
            if current.as_deref() != Some(wrap) {
                let rebuilt = match wrap {
                    "inline" => inline_from(container),
                    other => anchor_from(
                        &if container.local_name() == "anchor" {
                            inline_from(container)
                        } else {
                            container.clone()
                        },
                        other,
                    ),
                };
                *container = rebuilt;
            }
            if let Some(margin) = margin {
                set_margin(container, margin);
            }
        }
    }
}
