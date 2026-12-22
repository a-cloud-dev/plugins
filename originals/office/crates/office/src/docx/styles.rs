use std::collections::BTreeMap;

use serde_json::Value;

use super::opaque::Opaques;
use super::ppr;
use super::runs::marks_of_rpr;
use crate::model::{DocDefaults, DocStyle, ParagraphFormat, RunFormat};
use crate::xml::Element;

#[derive(Clone, Debug, Default)]
pub struct StyleIndex {
    pub styles: Vec<DocStyle>,
    pub defaults: Option<DocDefaults>,
    pub names: BTreeMap<String, String>,
}

pub fn run_format(rpr: Option<&Element>) -> RunFormat {
    let mut scratch = Opaques::default();
    let mut format = RunFormat::default();
    for mark in marks_of_rpr(rpr, &mut scratch) {
        match mark.kind.as_str() {
            "bold" => format.bold = Some(true),
            "italic" => format.italic = Some(true),
            "underline" => format.underline = Some(true),
            "strike" => format.strike = Some(true),
            "textStyle" => {
                let attrs = mark.attrs.unwrap_or_default();
                format.color = attrs
                    .get("color")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                format.font_family = attrs
                    .get("fontFamily")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                format.font_size = attrs.get("fontSize").and_then(Value::as_f64);
            }
            _ => {}
        }
    }
    format
}

pub fn paragraph_format(properties: Option<&Element>) -> ParagraphFormat {
    let Some(properties) = properties else {
        return ParagraphFormat::default();
    };
    ParagraphFormat {
        align: ppr::align(properties),
        indent: ppr::indent(properties).and_then(|value| serde_json::from_value(value).ok()),
        spacing: ppr::spacing(properties),
    }
}

fn overlay_run(base: &RunFormat, top: &RunFormat) -> RunFormat {
    RunFormat {
        bold: top.bold.or(base.bold),
        italic: top.italic.or(base.italic),
        underline: top.underline.or(base.underline),
        strike: top.strike.or(base.strike),
        color: top.color.clone().or_else(|| base.color.clone()),
        font_family: top.font_family.clone().or_else(|| base.font_family.clone()),
        font_size: top.font_size.or(base.font_size),
    }
}

fn overlay_paragraph(base: &ParagraphFormat, top: &ParagraphFormat) -> ParagraphFormat {
    ParagraphFormat {
        align: top.align.clone().or_else(|| base.align.clone()),
        indent: top.indent.clone().or_else(|| base.indent.clone()),
        spacing: top.spacing.clone().or_else(|| base.spacing.clone()),
    }
}

impl StyleIndex {
    pub fn read(root: &Element) -> Self {
        let defaults = root.child("docDefaults").map(|element| {
            let run = run_format(element.child("rPrDefault").and_then(|d| d.child("rPr")));
            DocDefaults {
                font_family: run.font_family.unwrap_or_else(|| "Calibri".into()),
                font_size: run.font_size.unwrap_or(11.0),
                paragraph: paragraph_format(
                    element.child("pPrDefault").and_then(|d| d.child("pPr")),
                ),
            }
        });
        let mut styles: Vec<DocStyle> = root
            .elements()
            .filter(|element| element.local_name() == "style")
            .map(|element| DocStyle {
                id: element.attr("styleId").unwrap_or_default().to_owned(),
                name: element
                    .child("name")
                    .and_then(|name| name.attr("val"))
                    .unwrap_or_default()
                    .to_owned(),
                kind: element.attr("type").unwrap_or("paragraph").to_owned(),
                based_on: element
                    .child("basedOn")
                    .and_then(|b| b.attr("val"))
                    .map(str::to_owned),
                paragraph: paragraph_format(element.child("pPr")),
                run: run_format(element.child("rPr")),
            })
            .collect();
        flatten(&mut styles);
        let names = styles
            .iter()
            .map(|s| (s.name.to_ascii_lowercase(), s.id.clone()))
            .collect();
        Self {
            styles,
            defaults,
            names,
        }
    }

    pub fn heading_level(&self, style_id: &str) -> Option<u8> {
        let name = self
            .styles
            .iter()
            .find(|s| s.id == style_id)?
            .name
            .to_ascii_lowercase();
        let level = name.strip_prefix("heading ")?.trim().parse::<u8>().ok()?;
        (1..=9).contains(&level).then_some(level)
    }

    pub fn id_of_heading(&self, level: u8) -> String {
        self.names
            .get(&format!("heading {level}"))
            .cloned()
            .unwrap_or_else(|| format!("Heading{level}"))
    }
}

fn flatten(styles: &mut [DocStyle]) {
    let originals: BTreeMap<String, DocStyle> = styles
        .iter()
        .map(|style| (style.id.clone(), style.clone()))
        .collect();
    for style in styles.iter_mut() {
        let mut chain = vec![style.clone()];
        let mut next = style.based_on.clone();
        while let Some(parent) = next.and_then(|id| originals.get(&id)) {
            if chain.len() > 16 {
                break;
            }
            chain.push(parent.clone());
            next = parent.based_on.clone();
        }
        let mut run = RunFormat::default();
        let mut paragraph = ParagraphFormat::default();
        for item in chain.iter().rev() {
            run = overlay_run(&run, &item.run);
            paragraph = overlay_paragraph(&paragraph, &item.paragraph);
        }
        style.run = run;
        style.paragraph = paragraph;
    }
}

#[derive(Clone, Debug, Default)]
pub struct Numbering {
    nums: BTreeMap<i64, i64>,
    levels: BTreeMap<(i64, i64), (String, String, i64)>,
    overrides: BTreeMap<(i64, i64), i64>,
}

impl Numbering {
    pub fn read(root: &Element) -> Self {
        let mut numbering = Self::default();
        for element in root.elements() {
            match element.local_name() {
                "abstractNum" => numbering.read_abstract(element),
                "num" => {
                    let id = element.attr("numId").and_then(|v| v.parse().ok());
                    let abs = element
                        .child("abstractNumId")
                        .and_then(|a| a.attr("val"))
                        .and_then(|v| v.parse().ok());
                    if let (Some(id), Some(abs)) = (id, abs) {
                        numbering.nums.insert(id, abs);
                        numbering.read_overrides(id, element);
                    }
                }
                _ => {}
            }
        }
        numbering
    }

    fn read_abstract(&mut self, element: &Element) {
        let Some(id) = element
            .attr("abstractNumId")
            .and_then(|v| v.parse::<i64>().ok())
        else {
            return;
        };
        for level in element.elements().filter(|e| e.local_name() == "lvl") {
            let Some(index) = level.attr("ilvl").and_then(|v| v.parse::<i64>().ok()) else {
                continue;
            };
            let format = level
                .child("numFmt")
                .and_then(|f| f.attr("val"))
                .unwrap_or("decimal");
            let text = level
                .child("lvlText")
                .and_then(|f| f.attr("val"))
                .unwrap_or_default();
            let start = level
                .child("start")
                .and_then(|s| s.attr("val"))
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(1);
            self.levels
                .insert((id, index), (format.to_owned(), text.to_owned(), start));
        }
    }

    fn read_overrides(&mut self, num_id: i64, element: &Element) {
        for over in element
            .elements()
            .filter(|e| e.local_name() == "lvlOverride")
        {
            let level = over.attr("ilvl").and_then(|v| v.parse::<i64>().ok());
            let start = over
                .child("startOverride")
                .and_then(|s| s.attr("val"))
                .and_then(|v| v.parse::<i64>().ok());
            if let (Some(level), Some(start)) = (level, start) {
                self.overrides.insert((num_id, level), start);
            }
        }
    }

    pub fn describe(&self, num_id: i64, level: i64) -> Option<(String, String, i64)> {
        let abs = self.nums.get(&num_id)?;
        let (format, text, start) = self.levels.get(&(*abs, level)).cloned()?;
        let start = self
            .overrides
            .get(&(num_id, level))
            .copied()
            .unwrap_or(start);
        Some((format, text, start))
    }
}
