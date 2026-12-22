use serde_json::{Value, json};

use super::nodes::{attrs_of, mark, mark_attr};
use super::opaque::Opaques;
use crate::error::Result;
use crate::limits::Limits;
use crate::model::DocMark;
use crate::xml::{Element, parse_xml, to_xml};

const RPR_ORDER: [&str; 38] = [
    "rStyle",
    "rFonts",
    "b",
    "bCs",
    "i",
    "iCs",
    "caps",
    "smallCaps",
    "strike",
    "dstrike",
    "outline",
    "shadow",
    "emboss",
    "imprint",
    "noProof",
    "snapToGrid",
    "vanish",
    "webHidden",
    "color",
    "spacing",
    "w",
    "kern",
    "position",
    "sz",
    "szCs",
    "highlight",
    "u",
    "effect",
    "bdr",
    "shd",
    "fitText",
    "vertAlign",
    "rtl",
    "cs",
    "em",
    "lang",
    "eastAsianLayout",
    "specVanish",
];

const MARK_RANK: [&str; 8] = [
    "bold",
    "italic",
    "underline",
    "strike",
    "subscript",
    "superscript",
    "textStyle",
    "highlight",
];

pub const WRAPPER_MARKS: [&str; 4] = ["link", "insertion", "deletion", "comment"];

pub fn is_wrapper(mark: &DocMark) -> bool {
    WRAPPER_MARKS.contains(&mark.kind.as_str())
}

fn on(element: &Element) -> bool {
    element.attrs.len() <= 1
        && element
            .attr("val")
            .is_none_or(|value| matches!(value, "1" | "true" | "on"))
}

fn only_val(element: &Element) -> Option<&str> {
    (element.attrs.len() == 1)
        .then(|| element.attr("val"))
        .flatten()
}

fn is_hex(value: &str) -> bool {
    value.len() == 6 && value.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn marks_of_rpr(rpr: Option<&Element>, opaques: &mut Opaques) -> Vec<DocMark> {
    let mut marks: Vec<DocMark> = Vec::new();
    let mut style = serde_json::Map::new();
    let mut opaque: Vec<DocMark> = Vec::new();
    for element in rpr.into_iter().flat_map(Element::elements) {
        let known = match element.local_name() {
            "b" if on(element) => Some(mark("bold", None)),
            "i" if on(element) => Some(mark("italic", None)),
            "strike" if on(element) => Some(mark("strike", None)),
            "u" => underline(element),
            "vertAlign" => match only_val(element) {
                Some("superscript") => Some(mark("superscript", None)),
                Some("subscript") => Some(mark("subscript", None)),
                _ => None,
            },
            "highlight" => only_val(element)
                .map(|color| mark("highlight", Some(attrs_of(&[("color", json!(color))])))),
            "color" => {
                if let Some(value) = only_val(element).filter(|value| is_hex(value)) {
                    style.insert("color".into(), json!(format!("#{value}")));
                    continue;
                }
                None
            }
            "sz" => {
                if let Some(size) = only_val(element).and_then(|value| value.parse::<u32>().ok()) {
                    style.insert("fontSize".into(), json!(f64::from(size) / 2.0));
                    continue;
                }
                None
            }
            "rFonts" => {
                if let Some(name) = font_name(element) {
                    style.insert("fontFamily".into(), json!(name));
                    continue;
                }
                None
            }
            _ => None,
        };
        match known {
            Some(found) => marks.push(found),
            None => opaque.push(mark(
                "opaqueMark",
                Some(attrs_of(&[("ref", json!(opaques.add(to_xml(element))))])),
            )),
        }
    }
    if !style.is_empty() {
        marks.push(mark("textStyle", Some(style.into_iter().collect())));
    }
    marks.sort_by_key(|item| {
        MARK_RANK
            .iter()
            .position(|name| *name == item.kind)
            .unwrap_or(99)
    });
    marks.extend(opaque);
    marks
}

fn underline(element: &Element) -> Option<DocMark> {
    match only_val(element) {
        Some("single") => Some(mark("underline", None)),
        Some("none") | None => None,
        Some(other) => Some(mark(
            "underline",
            Some(attrs_of(&[("style", json!(other))])),
        )),
    }
}

fn font_name(element: &Element) -> Option<&str> {
    let ascii = element.attr("ascii")?;
    element.attr("hAnsi")?;
    let simple = element
        .attrs
        .iter()
        .all(|(key, value)| matches!(crate::xml::local(key), "ascii" | "hAnsi") && value == ascii);
    simple.then_some(ascii)
}

fn child(name: &str, value: Option<&str>) -> Element {
    let mut element = Element::new(&format!("w:{name}"));
    if let Some(value) = value {
        element.set_attr("w:val", value);
    }
    element
}

pub fn rpr_of_marks(
    marks: &[DocMark],
    opaques: &Opaques,
    limits: &Limits,
) -> Result<Option<Element>> {
    let mut rpr = Element::new("w:rPr");
    let mut children: Vec<Element> = Vec::new();
    for item in marks.iter().filter(|item| !is_wrapper(item)) {
        match item.kind.as_str() {
            "bold" => children.push(child("b", None)),
            "italic" => children.push(child("i", None)),
            "strike" => children.push(child("strike", None)),
            "underline" => {
                let style = mark_attr(item, "style")
                    .and_then(Value::as_str)
                    .unwrap_or("single");
                children.push(child("u", Some(style)));
            }
            "subscript" => children.push(child("vertAlign", Some("subscript"))),
            "superscript" => children.push(child("vertAlign", Some("superscript"))),
            "highlight" => {
                let color = mark_attr(item, "color")
                    .and_then(Value::as_str)
                    .unwrap_or("yellow");
                children.push(child("highlight", Some(color)));
            }
            "textStyle" => text_style(item, &mut children),
            "opaqueMark" => {
                let reference = mark_attr(item, "ref")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let xml = opaques.get(reference).ok_or_else(|| {
                    crate::error::OfficeError::Model(format!(
                        "unknown opaque reference {reference}"
                    ))
                })?;
                children.push(parse_xml(xml, limits)?);
            }
            _ => {}
        }
    }
    children.sort_by_key(|element| {
        RPR_ORDER
            .iter()
            .position(|name| *name == element.local_name())
            .unwrap_or(1000)
    });
    for element in children {
        rpr.push(element);
    }
    Ok((!rpr.children.is_empty()).then_some(rpr))
}

fn text_style(item: &DocMark, children: &mut Vec<Element>) {
    if let Some(color) = mark_attr(item, "color").and_then(Value::as_str) {
        children.push(child("color", Some(color.trim_start_matches('#'))));
    }
    if let Some(size) = mark_attr(item, "fontSize").and_then(Value::as_f64) {
        children.push(child(
            "sz",
            Some(&format!("{}", (size * 2.0).round() as i64)),
        ));
    }
    if let Some(name) = mark_attr(item, "fontFamily").and_then(Value::as_str) {
        let mut fonts = Element::new("w:rFonts");
        fonts.set_attr("w:ascii", name);
        fonts.set_attr("w:hAnsi", name);
        children.push(fonts);
    }
}
