use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct SlideSize {
    #[ts(type = "number")]
    pub cx: i64,
    #[ts(type = "number")]
    pub cy: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct PresentationModel {
    pub size: SlideSize,
    pub slides: Vec<Slide>,
    pub layouts: Vec<SlideLayout>,
    pub theme: ThemeInfo,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct Slide {
    pub id: String,
    pub layout_id: String,
    pub hidden: bool,
    pub has_transition: bool,
    pub background: Option<Fill>,
    pub shapes: Vec<Shape>,
    pub notes: Option<TextBody>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct SlideLayout {
    pub id: String,
    pub name: String,
    pub background: Option<Fill>,
    pub placeholders: Vec<PlaceholderBox>,
    pub decor: Vec<Shape>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct PlaceholderBox {
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub kind: String,
    pub idx: Option<u32>,
    pub geometry: Option<Geometry>,
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub level: Option<TextLevel>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct TextLevel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub align: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bold: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bullet: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ThemeInfo {
    pub colors: BTreeMap<String, String>,
    pub major_font: String,
    pub minor_font: String,
    #[serde(default)]
    #[ts(type = "{ [style: string]: Array<TextLevel> }")]
    pub text_styles: BTreeMap<String, Vec<TextLevel>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct Geometry {
    #[ts(type = "number")]
    pub x: i64,
    #[ts(type = "number")]
    pub y: i64,
    #[ts(type = "number")]
    pub cx: i64,
    #[ts(type = "number")]
    pub cy: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub rotation: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub flip_h: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub flip_v: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Fill {
    None,
    Solid {
        color: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        theme: Option<String>,
    },
    Opaque {
        label: String,
        #[serde(rename = "ref")]
        #[ts(rename = "ref")]
        reference: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        color: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        src: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct Line {
    pub color: Option<String>,
    pub width: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dash: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct Placeholder {
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub kind: String,
    pub idx: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct ShapeBase {
    pub id: String,
    pub name: String,
    pub geometry: Option<Geometry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub hidden: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub alt: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Shape {
    Text {
        #[serde(flatten)]
        base: ShapeBase,
        placeholder: Option<Placeholder>,
        preset: Option<String>,
        fill: Option<Fill>,
        line: Option<Line>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        shadow: Option<bool>,
        text: TextBody,
    },
    Image {
        #[serde(flatten)]
        base: ShapeBase,
        src: String,
        crop: Option<Crop>,
        line: Option<Line>,
    },
    Table {
        #[serde(flatten)]
        base: ShapeBase,
        #[ts(type = "number[]")]
        columns: Vec<i64>,
        #[serde(default, skip_serializing_if = "Option::is_none", rename = "columnIds")]
        #[ts(optional, rename = "columnIds")]
        column_ids: Option<Vec<String>>,
        rows: Vec<TableRow>,
    },
    Group {
        #[serde(flatten)]
        base: ShapeBase,
        children: Vec<Shape>,
    },
    Line {
        #[serde(flatten)]
        base: ShapeBase,
        start: Point,
        end: Point,
        line: Option<Line>,
        head: Option<String>,
        tail: Option<String>,
    },
    Opaque {
        #[serde(flatten)]
        base: ShapeBase,
        label: String,
        #[serde(rename = "ref")]
        #[ts(rename = "ref")]
        reference: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        text: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct Point {
    #[ts(type = "number")]
    pub x: i64,
    #[ts(type = "number")]
    pub y: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct Crop {
    pub l: f64,
    pub t: f64,
    pub r: f64,
    pub b: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct TableRow {
    pub id: String,
    #[ts(type = "number")]
    pub height: i64,
    pub cells: Vec<TableCell>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct TableCell {
    pub text: TextBody,
    pub colspan: u32,
    pub rowspan: u32,
    pub merged: bool,
    pub fill: Option<Fill>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
pub struct TextBody {
    pub paragraphs: Vec<SlideParagraph>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub anchor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub wrap: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub autofit: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SlideParagraph {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub align: Option<String>,
    pub level: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bullet: Option<Bullet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub space_before: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub space_after: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub line_spacing: Option<f64>,
    pub runs: Vec<SlideRun>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Bullet {
    None,
    Char { char: String },
    Auto { scheme: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SlideRun {
    Text {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        bold: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        italic: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        underline: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        strike: Option<bool>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        size: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        color: Option<String>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "fontFamily"
        )]
        #[ts(optional, rename = "fontFamily")]
        font_family: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        href: Option<String>,
    },
    Break,
    Field {
        field: String,
        text: String,
    },
}
