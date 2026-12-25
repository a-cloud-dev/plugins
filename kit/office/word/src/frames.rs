use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Arc;

use wordcraft_engine::doc::para::{Anchor, Float, FloatAlign, ShapeKind, Wrap};
use wordcraft_engine::doc::props::Rgb;
use wordcraft_engine::doc::{Block, Blocks, Document, InlineObject};

use crate::edges::{cut, mark};
use crate::measures::told;

const PLACE: &str = "officeplace7f3a";
const MARK: &str = "officeframe7f3a";
const FAR: f32 = 1500.0;

type Media = BTreeMap<String, Arc<Vec<u8>>>;

struct Frame {
    look: String,
    words: bool,
    copy: String,
}

struct Shape {
    look: String,
    story: Option<u32>,
    copy: String,
}

pub(crate) struct Frames {
    pub(crate) document: Document,
    frames: Vec<Frame>,
}

fn twips(points: f32) -> i32 {
    (points.clamp(-FAR, FAR) * 20.0).round() as i32
}

pub(crate) const KINDS: &[(ShapeKind, u32)] = &[
    (ShapeKind::Rectangle, 1),
    (ShapeKind::RoundedRectangle, 2),
    (ShapeKind::Ellipse, 3),
    (ShapeKind::Diamond, 4),
    (ShapeKind::Triangle, 5),
    (ShapeKind::RightTriangle, 6),
    (ShapeKind::Star, 12),
    (ShapeKind::Arrow, 13),
    (ShapeKind::Frame, 75),
    (ShapeKind::Line, 20),
    (ShapeKind::StraightConnector, 32),
    (ShapeKind::ElbowConnector, 34),
    (ShapeKind::CurvedConnector, 38),
    (ShapeKind::ArrowLeft, 66),
    (ShapeKind::ArrowDown, 67),
    (ShapeKind::ArrowUp, 68),
    (ShapeKind::Heart, 74),
    (ShapeKind::FlowchartOr, 124),
    (ShapeKind::TextBox, 202),
];

fn number(kind: ShapeKind) -> Option<u32> {
    let held = KINDS.iter().find(|(one, _)| *one == kind)?;
    Some(held.1)
}

fn described(object: &InlineObject) -> String {
    let mut text = String::new();
    for unit in object.alt_text().encode_utf16() {
        match char::from_u32(u32::from(unit)) {
            Some(one) if one == ' ' || one.is_ascii_alphanumeric() => text.push(one),
            _ => {
                let _ = write!(text, "\\u{}?", unit.cast_signed());
            }
        }
    }
    match text.is_empty() {
        true => text,
        false => say("wzDescription", text),
    }
}

pub(crate) fn say(name: &str, value: impl std::fmt::Display) -> String {
    format!("{{\\sp{{\\sn {name}}}{{\\sv {value}}}}}")
}

pub(crate) fn colour(Rgb(red, green, blue): Rgb) -> u32 {
    u32::from(red) | u32::from(green) << 8 | u32::from(blue) << 16
}

fn aligned(align: Option<FloatAlign>) -> Option<u32> {
    align.map(|align| match align {
        FloatAlign::Start | FloatAlign::Inside => 1,
        FloatAlign::Center => 2,
        FloatAlign::End | FloatAlign::Outside => 3,
    })
}

fn anchored(anchor: Anchor, words: [&'static str; 3]) -> (&'static str, u32) {
    let [page, margin, near] = words;
    match anchor {
        Anchor::Page | Anchor::LeftMargin | Anchor::TopMargin => (page, 1),
        Anchor::Margin
        | Anchor::RightMargin
        | Anchor::BottomMargin
        | Anchor::InsideMargin
        | Anchor::OutsideMargin => (margin, 0),
        Anchor::Column | Anchor::Paragraph | Anchor::Character | Anchor::Line => (near, 2),
    }
}

fn wrapped(wrap: Wrap) -> &'static str {
    match wrap {
        Wrap::Inline | Wrap::TopAndBottom => "\\shpwr1",
        Wrap::Square => "\\shpwr2",
        Wrap::Tight => "\\shpwr4",
        Wrap::Through => "\\shpwr5",
        Wrap::BehindText => "\\shpwr3\\shpfblwtxt1",
        Wrap::InFrontOfText => "\\shpwr3\\shpfblwtxt0",
    }
}

fn placed(float: &Float, (w, h): (f32, f32)) -> String {
    let inline = float.wrap == Wrap::Inline;
    let (x, y) = if inline {
        (0.0, 0.0)
    } else {
        (float.x, float.y)
    };
    let across = ["\\shpbxpage", "\\shpbxmargin", "\\shpbxcolumn"];
    let down = ["\\shpbypage", "\\shpbymargin", "\\shpbypara"];
    let (h_word, h_from) = anchored(float.h_rel, across);
    let (v_word, v_from) = anchored(float.v_rel, down);
    let mut out = format!(
        "\\shpleft{}\\shptop{}\\shpright{}\\shpbottom{}",
        twips(x),
        twips(y),
        twips(x + w),
        twips(y + h)
    );
    out.push_str(&format!("{h_word}{v_word}{}", wrapped(float.wrap)));
    if inline {
        let line = [("posrelh", 3), ("posrelv", 3), ("fPseudoInline", 1)];
        line.iter()
            .for_each(|(name, value)| out.push_str(&say(name, value)));
        return out;
    }
    for (name, from, align) in [
        ("h", h_from, aligned(float.h_align)),
        ("v", v_from, aligned(float.v_align)),
    ] {
        out.push_str(&say(&format!("posrel{name}"), from));
        if let Some(align) = align {
            out.push_str(&say(&format!("pos{name}"), align));
        }
    }
    out
}

fn turned(float: &Float) -> String {
    let mut look = String::new();
    if float.rot != 0.0 {
        look.push_str(&say("rotation", (float.rot * 65536.0).round() as i32));
    }
    for (name, on) in [("fFlipH", float.flip_h), ("fFlipV", float.flip_v)] {
        if on {
            look.push_str(&say(name, 1));
        }
    }
    look
}

fn photo(media: &Media, object: &InlineObject) -> Option<Shape> {
    let InlineObject::Image {
        media: name,
        w,
        h,
        float,
        crop,
        ..
    } = object
    else {
        return None;
    };
    let bytes = media.get(name).filter(|_| object.is_floating())?;
    let kind = match bytes.get(..3)? {
        [0x89, b'P', b'N'] => "\\pngblip",
        [0xff, 0xd8, 0xff] => "\\jpegblip",
        _ => return None,
    };
    let mut look = placed(float, (*w, *h));
    look.push_str(&say("shapeType", 75));
    look.push_str(&turned(float));
    let sides = ["Left", "Top", "Right", "Bottom"].iter().zip(crop);
    for (side, part) in sides.filter(|(_, part)| **part != 0.0) {
        let share = (part * 65536.0).round() as i32;
        look.push_str(&say(&format!("cropFrom{side}"), share));
    }
    look.push_str(&say("fLine", 0));
    let mut picture = format!(
        "{{\\pict{kind}\\picwgoal{}\\pichgoal{} ",
        twips(*w),
        twips(*h)
    );
    for byte in bytes.iter() {
        let _ = write!(picture, "{byte:02x}");
    }
    picture.push('}');
    look.push_str(&say("pib", &picture));
    look.push_str(&described(object));
    Some(Shape {
        look,
        story: None,
        copy: format!("{{\\shprslt {picture}}}"),
    })
}

fn drawn(media: &Media, object: &InlineObject) -> Option<Shape> {
    if let Some(shape) = photo(media, object) {
        return Some(shape);
    }
    let InlineObject::Shape {
        kind,
        w,
        h,
        fill,
        stroke,
        stroke_width,
        float,
        story,
        ..
    } = object
    else {
        return None;
    };
    let kind = number(*kind).or(story.map(|_| 202))?;
    let mut look = placed(float, (*w, *h));
    look.push_str(&say("shapeType", kind));
    look.push_str(&turned(float));
    look.push_str(&described(object));
    look.push_str(&say("fFilled", u8::from(fill.is_some())));
    if let Some(fill) = fill {
        look.push_str(&say("fillColor", colour(fill.main_color())));
    }
    look.push_str(&say("fLine", u8::from(stroke.is_some())));
    if let Some(stroke) = stroke {
        look.push_str(&say("lineColor", colour(*stroke)));
        look.push_str(&say("lineWidth", (stroke_width * 12700.0).round() as i32));
    }
    Some(Shape {
        look,
        story: *story,
        copy: String::new(),
    })
}

fn take(media: &Media, blocks: &mut Blocks, found: &mut Vec<Shape>) {
    for block in blocks {
        let drawing = |object: &InlineObject| drawn(media, object).is_some();
        let plain = block
            .as_para()
            .is_some_and(|one| !one.objects.iter().any(drawing));
        if plain {
            continue;
        }
        match Arc::make_mut(block) {
            Block::Para(paragraph) => {
                for object in &mut paragraph.objects {
                    let Some(shape) = drawn(media, object) else {
                        continue;
                    };
                    *object = told(format!("{PLACE}{}.", found.len()));
                    found.push(shape);
                }
            }
            Block::Table(table) => {
                let cells = table.rows.iter_mut().flat_map(|row| &mut row.cells);
                cells.for_each(|cell| take(media, &mut cell.blocks, found));
            }
        }
    }
}

pub(crate) fn framed(document: &Document) -> Option<Frames> {
    let mut out = document.clone();
    let mut found = Vec::new();
    take(&document.media, &mut out.body, &mut found);
    let ends = [&out.last_section.headers, &out.last_section.footers];
    let edges: Vec<u32> = ends
        .iter()
        .flat_map(|set| [set.default, set.even, set.first])
        .flatten()
        .collect();
    for (id, part) in &mut out.parts {
        if edges.contains(id) {
            take(&document.media, &mut part.blocks, &mut found);
        }
    }
    if found.is_empty() {
        return None;
    }
    let mut frames = Vec::new();
    for (index, shape) in found.into_iter().enumerate() {
        out.body.push(mark(MARK, index));
        let part = shape.story.and_then(|story| document.parts.get(&story));
        out.body
            .extend(part.into_iter().flat_map(|part| part.blocks.clone()));
        let words = part.is_some();
        let Shape { look, copy, .. } = shape;
        frames.push(Frame { look, words, copy });
    }
    out.body.push(mark(MARK, frames.len()));
    Some(Frames {
        document: out,
        frames,
    })
}

impl Frames {
    pub(crate) fn set_in(&self, text: &str) -> Option<String> {
        let cuts: Vec<_> = (0..=self.frames.len())
            .map(|index| cut(text, MARK, index))
            .collect::<Option<_>>()?;
        let (from, to) = (cuts.first()?.0, cuts.last()?.1);
        let mut out = format!("{}{}", text.get(..from)?, text.get(to..)?.trim_start());
        for (index, frame) in self.frames.iter().enumerate() {
            let inner = text.get(cuts.get(index)?.1..cuts.get(index + 1)?.0)?;
            let words = if frame.words {
                format!("{{\\shptxt {}}}", inner.trim())
            } else {
                String::new()
            };
            let shape = format!(
                "{{\\shp{{\\*\\shpinst{}{words}}}{}}}",
                frame.look, frame.copy
            );
            out = out.replace(&format!("{PLACE}{index}."), &shape);
        }
        Some(out)
    }
}
