use std::collections::BTreeMap;

use super::xml::{Step, each, local, value};
use crate::transfer::joined;

#[derive(Clone, Debug, Default)]
pub struct Style {
    based_on: String,
    pub level: Option<u8>,
    pub list: Option<(String, u8)>,
    pub is_contents: bool,
    pub is_code: bool,
}

pub struct Target {
    pub address: String,
    pub is_far: bool,
}

#[derive(Default)]
pub struct Parts {
    pub styles: BTreeMap<String, Style>,
    pub numbered: BTreeMap<(String, u8), bool>,
    pub targets: BTreeMap<String, Target>,
}

fn told_by_name(style: &mut Style, name: &str) {
    let name = name.to_lowercase();
    style.is_contents = name.starts_with("toc ") || name == "contents heading";
    style.is_code = name.contains("code") || name.contains("preformatted");
    if name == "title" {
        style.level = Some(1);
    } else if let Some(level) = name.strip_prefix("heading ") {
        style.level = level.parse().ok().filter(|level| (1..=9).contains(level));
    }
}

pub fn styles(text: &str) -> BTreeMap<String, Style> {
    let mut found: BTreeMap<String, Style> = BTreeMap::new();
    let mut id = String::new();
    each(text, |step| {
        let Step::Opens(tag) = step else {
            return;
        };
        let told = || value(tag, "val").unwrap_or_default();
        if local(tag.name().as_ref()) == "style" {
            id = value(tag, "styleId").unwrap_or_default();
            found.insert(id.clone(), Style::default());
            return;
        }
        let Some(style) = found.get_mut(&id) else {
            return;
        };
        match local(tag.name().as_ref()) {
            "name" => told_by_name(style, &told()),
            "basedOn" => style.based_on = told(),
            "outlineLvl" if style.level.is_none() => {
                let level = told().parse().ok().filter(|level: &u8| *level < 9);
                style.level = level.map(|level| level + 1);
            }
            "numId" => style.list = Some((told(), style.list.take().map_or(0, |list| list.1))),
            "ilvl" => {
                let list = style.list.take().unwrap_or_default();
                style.list = Some((list.0, told().parse().unwrap_or(0)));
            }
            _ => {}
        }
    });
    inherit(&mut found);
    found
}

fn inherit(styles: &mut BTreeMap<String, Style>) {
    for _ in 0..4 {
        let known = styles.clone();
        for style in styles.values_mut() {
            let Some(above) = known.get(&style.based_on) else {
                continue;
            };
            if style.level.is_none() && !style.is_contents {
                style.level = above.level;
            }
            if style.list.is_none() {
                style.list.clone_from(&above.list);
            }
            style.is_code |= above.is_code;
        }
    }
}

pub fn numbered(text: &str) -> BTreeMap<(String, u8), bool> {
    let mut shapes: BTreeMap<(String, u8), bool> = BTreeMap::new();
    let mut found = BTreeMap::new();
    let (mut shape, mut level, mut number) = (String::new(), 0, String::new());
    each(text, |step| {
        let Step::Opens(tag) = step else {
            return;
        };
        let told = |name: &str| value(tag, name).unwrap_or_default();
        match local(tag.name().as_ref()) {
            "abstractNum" => shape = told("abstractNumId"),
            "lvl" => level = told("ilvl").parse().unwrap_or(0),
            "numFmt" => {
                let is_numbered = !matches!(told("val").as_str(), "bullet" | "none");
                shapes.insert((shape.clone(), level), is_numbered);
            }
            "num" => number = told("numId"),
            "abstractNumId" => {
                let shape = told("val");
                let levels = shapes.iter().filter(|((held, _), _)| *held == shape);
                found.extend(levels.map(|((_, level), is)| ((number.clone(), *level), *is)));
            }
            _ => {}
        }
    });
    found
}

pub fn targets(text: &str) -> BTreeMap<String, Target> {
    let mut found = BTreeMap::new();
    each(text, |step| {
        let Step::Opens(tag) = step else {
            return;
        };
        let told = |name: &str| value(tag, name).unwrap_or_default();
        if local(tag.name().as_ref()) == "Relationship" {
            let is_far = told("TargetMode") == "External";
            let address = told("Target");
            let address = if is_far {
                address
            } else {
                joined("word/document.xml", &address)
            };
            found.insert(told("Id"), Target { address, is_far });
        }
    });
    found
}
