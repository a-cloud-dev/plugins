use serde_json::{Value, json};

use crate::xml::Element;

const PPR_ORDER: [&str; 33] = [
    "pStyle",
    "keepNext",
    "keepLines",
    "pageBreakBefore",
    "framePr",
    "widowControl",
    "numPr",
    "suppressLineNumbers",
    "pBdr",
    "shd",
    "tabs",
    "suppressAutoHyphens",
    "kinsoku",
    "wordWrap",
    "overflowPunct",
    "topLinePunct",
    "autoSpaceDE",
    "autoSpaceDN",
    "bidi",
    "adjustRightInd",
    "snapToGrid",
    "spacing",
    "ind",
    "contextualSpacing",
    "mirrorIndents",
    "suppressOverlap",
    "jc",
    "textDirection",
    "textAlignment",
    "textboxTightWrap",
    "outlineLvl",
    "divId",
    "cnfStyle",
];

fn twips(element: &Element, key: &str) -> Option<f64> {
    element
        .attr(key)?
        .parse::<i64>()
        .ok()
        .map(|value| value as f64 / 20.0)
}

pub fn style_id(ppr: &Element) -> Option<String> {
    ppr.child("pStyle")?.attr("val").map(str::to_owned)
}

pub fn align(ppr: &Element) -> Option<String> {
    match ppr.child("jc")?.attr("val")? {
        "left" => Some("left".into()),
        "center" => Some("center".into()),
        "right" => Some("right".into()),
        "both" => Some("justify".into()),
        _ => None,
    }
}

pub fn indent(ppr: &Element) -> Option<Value> {
    let element = ppr.child("ind")?;
    let mut out = serde_json::Map::new();
    for (key, name) in [
        ("left", "left"),
        ("right", "right"),
        ("firstLine", "firstLine"),
        ("hanging", "hanging"),
    ] {
        if let Some(value) = twips(element, key) {
            out.insert(name.into(), json!(value));
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

pub fn spacing(ppr: &Element) -> Option<Value> {
    let element = ppr.child("spacing")?;
    let mut out = serde_json::Map::new();
    for key in ["before", "after"] {
        if let Some(value) = twips(element, key) {
            out.insert(key.into(), json!(value));
        }
    }
    let rule = element.attr("lineRule").unwrap_or("auto");
    if let Some(line) = element
        .attr("line")
        .and_then(|value| value.parse::<i64>().ok())
    {
        let value = if rule == "auto" {
            line as f64 / 240.0
        } else {
            line as f64 / 20.0
        };
        out.insert("line".into(), json!(value));
        out.insert("lineRule".into(), json!(rule));
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

pub fn numbering(ppr: &Element) -> Option<(i64, i64)> {
    let element = ppr.child("numPr")?;
    let id = element.child("numId")?.attr("val")?.parse().ok()?;
    let level = element
        .child("ilvl")
        .and_then(|e| e.attr("val"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    Some((id, level))
}

fn put(ppr: &mut Element, element: Element) {
    ppr.remove_child(element.local_name());
    let rank = PPR_ORDER
        .iter()
        .position(|n| *n == element.local_name())
        .unwrap_or(1000);
    let at = ppr
        .children
        .iter()
        .position(|node| match node {
            crate::xml::Node::Element(other) => {
                PPR_ORDER
                    .iter()
                    .position(|n| *n == other.local_name())
                    .unwrap_or(1000)
                    > rank
            }
            crate::xml::Node::Text(_) => false,
        })
        .unwrap_or(ppr.children.len());
    ppr.children.insert(at, crate::xml::Node::Element(element));
}

fn val_element(name: &str, value: &str) -> Element {
    let mut element = Element::new(&format!("w:{name}"));
    element.set_attr("w:val", value);
    element
}

pub fn set_style(ppr: &mut Element, id: Option<&str>) {
    match id {
        Some(id) => put(ppr, val_element("pStyle", id)),
        None => ppr.remove_child("pStyle"),
    }
}

pub fn set_align(ppr: &mut Element, align: Option<&str>) {
    let word = match align {
        Some("justify") => Some("both"),
        other => other,
    };
    match word {
        Some(value) => put(ppr, val_element("jc", value)),
        None => ppr.remove_child("jc"),
    }
}

fn attr_twips(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)?
        .as_f64()
        .map(|pt| format!("{}", (pt * 20.0).round() as i64))
}

pub fn set_indent(ppr: &mut Element, indent: Option<&Value>) {
    let mut element = ppr
        .child("ind")
        .cloned()
        .unwrap_or_else(|| Element::new("w:ind"));
    for key in ["left", "right", "firstLine", "hanging"] {
        element.remove_attr(&format!("w:{key}"));
        if let Some(value) = indent.and_then(|v| attr_twips(v, key)) {
            element.set_attr(&format!("w:{key}"), &value);
        }
    }
    if element.attrs.is_empty() {
        ppr.remove_child("ind");
    } else {
        put(ppr, element);
    }
}

pub fn set_spacing(ppr: &mut Element, spacing: Option<&Value>) {
    let mut element = ppr
        .child("spacing")
        .cloned()
        .unwrap_or_else(|| Element::new("w:spacing"));
    for key in ["before", "after", "line", "lineRule"] {
        element.remove_attr(&format!("w:{key}"));
    }
    if let Some(value) = spacing {
        for key in ["before", "after"] {
            if let Some(twips) = attr_twips(value, key) {
                element.set_attr(&format!("w:{key}"), &twips);
            }
        }
        if let Some(line) = value.get("line").and_then(Value::as_f64) {
            let rule = value
                .get("lineRule")
                .and_then(Value::as_str)
                .unwrap_or("auto");
            let unit = if rule == "auto" { 240.0 } else { 20.0 };
            element.set_attr("w:line", &format!("{}", (line * unit).round() as i64));
            element.set_attr("w:lineRule", rule);
        }
    }
    if element.attrs.is_empty() {
        ppr.remove_child("spacing");
    } else {
        put(ppr, element);
    }
}

pub fn set_numbering(ppr: &mut Element, numbering: Option<(i64, i64)>) {
    match numbering {
        Some((id, level)) => {
            let mut element = Element::new("w:numPr");
            element.push(val_element("ilvl", &level.to_string()));
            element.push(val_element("numId", &id.to_string()));
            put(ppr, element);
        }
        None => ppr.remove_child("numPr"),
    }
}
