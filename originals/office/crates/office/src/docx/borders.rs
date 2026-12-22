use serde_json::{Map, Value, json};

use crate::xml::{Element, Node};

const SIDES: [(&str, &[&str]); 6] = [
    ("top", &["top"]),
    ("left", &["left", "start"]),
    ("bottom", &["bottom"]),
    ("right", &["right", "end"]),
    ("insideH", &["insideH"]),
    ("insideV", &["insideV"]),
];

fn side_of(element: &Element) -> Option<Value> {
    let style = element.attr("val")?;
    let width = element
        .attr("sz")
        .and_then(|v| v.parse::<f64>().ok())
        .map_or(0.0, |eighths| eighths / 8.0);
    let color = match element.attr("color") {
        Some(color) if color != "auto" => format!("#{color}"),
        _ => "auto".to_owned(),
    };
    Some(json!({"style": style, "width": width, "color": color}))
}

pub fn read_borders(container: Option<&Element>) -> Option<Value> {
    let container = container?;
    let mut found = Map::new();
    for (key, names) in SIDES {
        let side = names
            .iter()
            .find_map(|name| container.child(name))
            .and_then(side_of);
        if let Some(side) = side {
            found.insert(key.to_owned(), side);
        }
    }
    (!found.is_empty()).then_some(Value::Object(found))
}

fn rank(name: &str) -> usize {
    let order = [
        "top", "left", "start", "bottom", "right", "end", "insideH", "insideV", "tl2br", "tr2bl",
    ];
    order.iter().position(|n| *n == name).unwrap_or(order.len())
}

fn write_side(existing: Option<&Element>, key: &str, side: &Value) -> Element {
    let name = existing.map_or_else(|| format!("w:{key}"), |e| e.name.clone());
    let mut element = existing.cloned().unwrap_or_else(|| Element::new(&name));
    element.set_attr("w:val", side["style"].as_str().unwrap_or("single"));
    let eighths = (side["width"].as_f64().unwrap_or(0.5) * 8.0).round() as i64;
    element.set_attr("w:sz", &eighths.clamp(0, 96).to_string());
    if element.attr("space").is_none() {
        element.set_attr("w:space", "0");
    }
    let color = match side["color"].as_str() {
        Some(color) if color != "auto" => color.trim_start_matches('#').to_owned(),
        _ => "auto".to_owned(),
    };
    element.remove_attr("w:themeColor");
    element.set_attr("w:color", &color);
    element
}

fn place(container: &mut Element, element: Element) {
    let at = container
        .children
        .iter()
        .position(|node| matches!(node, Node::Element(other) if rank(other.local_name()) > rank(element.local_name())))
        .unwrap_or(container.children.len());
    container.children.insert(at, Node::Element(element));
}

pub fn patch_borders(
    properties: &mut Element,
    name: &str,
    new: Option<&Value>,
    base: Option<&Value>,
    after: &[&str],
) {
    if new == base {
        return;
    }
    let mut container = properties
        .child(name)
        .cloned()
        .unwrap_or_else(|| Element::new(&format!("w:{name}")));
    for (key, names) in SIDES {
        let wanted = new.and_then(|v| v.get(key));
        if wanted == base.and_then(|v| v.get(key)) {
            continue;
        }
        let existing = names.iter().find_map(|n| container.child(n)).cloned();
        for n in names {
            container.remove_child(n);
        }
        if let Some(side) = wanted {
            place(&mut container, write_side(existing.as_ref(), key, side));
        }
    }
    properties.remove_child(name);
    if container.children.is_empty() {
        return;
    }
    let at = properties
        .children
        .iter()
        .rposition(|node| matches!(node, Node::Element(e) if after.contains(&e.local_name())))
        .map_or(0, |i| i + 1);
    properties.children.insert(at, Node::Element(container));
}
