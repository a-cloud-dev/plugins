use std::collections::{BTreeMap, HashMap};

use crate::model::TextLevel;
use crate::xml::Element;

const LEVELS: usize = 9;

fn level_of(properties: &Element) -> TextLevel {
    let run = properties.child("defRPr");
    TextLevel {
        size: run
            .and_then(|r| r.attr("sz"))
            .and_then(|v| v.parse::<f64>().ok())
            .map(|v| v / 100.0),
        align: properties.attr("algn").map(|a| {
            match a {
                "ctr" => "center",
                "r" => "right",
                "just" => "justify",
                _ => "left",
            }
            .to_owned()
        }),
        bold: run
            .and_then(|r| r.attr("b"))
            .map(|b| b == "1" || b == "true"),
        bullet: if properties.child("buNone").is_some() {
            Some(false)
        } else if properties.child("buChar").is_some() || properties.child("buAutoNum").is_some() {
            Some(true)
        } else {
            None
        },
    }
}

fn levels(style: &Element) -> Vec<TextLevel> {
    (1..=LEVELS)
        .map(|n| {
            style
                .child(&format!("lvl{n}pPr"))
                .map(level_of)
                .unwrap_or_default()
        })
        .collect()
}

pub fn master_styles(master: &Element) -> BTreeMap<String, Vec<TextLevel>> {
    let mut out = BTreeMap::new();
    let Some(styles) = master.child("txStyles") else {
        return out;
    };
    for (key, name) in [
        ("title", "titleStyle"),
        ("body", "bodyStyle"),
        ("other", "otherStyle"),
    ] {
        if let Some(style) = styles.child(name) {
            out.insert(key.to_owned(), levels(style));
        }
    }
    out
}

pub type PlaceholderKey = (String, Option<u32>);

pub fn placeholder_levels(root: &Element) -> HashMap<PlaceholderKey, TextLevel> {
    let mut out = HashMap::new();
    let Some(tree) = root.child("cSld").and_then(|c| c.child("spTree")) else {
        return out;
    };
    for shape in tree.elements().filter(|e| e.local_name() == "sp") {
        let Some(ph) = shape
            .child("nvSpPr")
            .and_then(|n| n.child("nvPr"))
            .and_then(|n| n.child("ph"))
        else {
            continue;
        };
        let Some(first) = shape
            .child("txBody")
            .and_then(|b| b.child("lstStyle"))
            .and_then(|l| l.child("lvl1pPr"))
        else {
            continue;
        };
        let kind = ph.attr("type").unwrap_or("body").to_owned();
        let idx = ph.attr("idx").and_then(|i| i.parse().ok());
        out.insert((kind, idx), level_of(first));
    }
    out
}
