use std::collections::HashMap;

use super::theme::Palette;
use crate::model::RichRun;
use crate::xml::Element;

#[derive(Clone, Debug, Default)]
pub struct SharedStrings {
    pub entries: Vec<SharedString>,
    pub lookup: HashMap<String, usize>,
}

#[derive(Clone, Debug)]
pub struct SharedString {
    pub text: String,
    pub rich: Option<Vec<RichRun>>,
}

pub fn plain_text(element: &Element) -> String {
    let mut out = String::new();
    for child in element.elements() {
        match child.local_name() {
            "t" => out.push_str(&child.text()),
            "r" => {
                if let Some(t) = child.child("t") {
                    out.push_str(&t.text());
                }
            }
            _ => {}
        }
    }
    out
}

pub fn rich_runs(element: &Element, palette: &Palette) -> Option<Vec<RichRun>> {
    let runs: Vec<&Element> = element
        .elements()
        .filter(|e| e.local_name() == "r")
        .collect();
    if runs.is_empty() {
        return None;
    }
    Some(
        runs.into_iter()
            .map(|run| {
                let properties = run.child("rPr");
                let flag = |name: &str| {
                    properties
                        .and_then(|p| p.child(name))
                        .map(|e| !matches!(e.attr("val"), Some("0" | "false")))
                };
                RichRun {
                    text: run.child("t").map(Element::text).unwrap_or_default(),
                    bold: flag("b"),
                    italic: flag("i"),
                    underline: flag("u"),
                    strike: flag("strike"),
                    color: properties
                        .and_then(|p| p.child("color"))
                        .and_then(|c| palette.resolve(c)),
                    font_family: properties
                        .and_then(|p| p.child("rFont"))
                        .and_then(|f| f.attr("val"))
                        .map(str::to_owned),
                    font_size: properties
                        .and_then(|p| p.child("sz"))
                        .and_then(|s| s.attr("val"))
                        .and_then(|v| v.parse().ok()),
                }
            })
            .collect(),
    )
}

impl SharedStrings {
    pub fn read(root: &Element, palette: &Palette) -> Self {
        let mut strings = Self::default();
        for (index, item) in root
            .elements()
            .filter(|e| e.local_name() == "si")
            .enumerate()
        {
            let text = plain_text(item);
            let rich = rich_runs(item, palette);
            if rich.is_none() {
                strings.lookup.entry(text.clone()).or_insert(index);
            }
            strings.entries.push(SharedString { text, rich });
        }
        strings
    }
}

impl SharedStrings {}
