use wordcraft_engine::doc::para::ShapeKind;
use wordcraft_engine::doc::picfx::PicFx;
use wordcraft_engine::doc::props::Rgb;
use wordcraft_engine::doc::{Document, InlineObject};

use crate::frames::{KINDS, colour, say};

const SHAPE: &[u8] = b"{\\shp";
const FROM: usize = 0x7f_3800;
const WIDE: f32 = 11.0;
const MOST: usize = 500;
const TRIES: usize = 4 * MOST;
const POINT: f32 = 12700.0;
const KNOWN: &[u32] = &[1, 2, 3, 4, 5, 6, 13, 66, 67, 68, 202];
const RECTANGLE: u32 = 1;
const PHOTO: u32 = 75;
const TAKEN: &[&str] = &["shapeType", "pib", "fLine", "lineWidth", "lineColor"];

enum What {
    Photo { bytes: Vec<u8>, crop: [f32; 4] },
    Drawing(ShapeKind),
}

struct Kept {
    what: What,
    alt: String,
    line: Option<(Rgb, f32)>,
}

pub(crate) struct Framed {
    pub(crate) bytes: Vec<u8>,
    kept: Vec<Kept>,
}

pub(crate) fn group(text: &[u8], from: usize) -> Option<&[u8]> {
    let mut deep = 0usize;
    let mut at = from;
    while let Some(byte) = text.get(at) {
        match byte {
            b'\\' => at += 1,
            b'{' => deep += 1,
            b'}' => {
                deep = deep.checked_sub(1)?;
                if deep == 0 {
                    return text.get(from..=at);
                }
            }
            _ => (),
        }
        at += 1;
    }
    None
}

pub(crate) fn find(text: &[u8], from: usize, wanted: &[u8]) -> Option<usize> {
    let rest = text.get(from..)?;
    let at = rest.windows(wanted.len()).position(|part| part == wanted)?;
    Some(from + at)
}

pub(crate) fn readable(text: &[u8]) -> bool {
    let raw =
        |part: &[u8]| part.starts_with(b"\\bin") && part.last().is_some_and(u8::is_ascii_digit);
    text.starts_with(b"{\\rtf") && !text.windows(5).any(raw)
}

fn next_shape(text: &[u8], from: usize) -> Option<usize> {
    let mut from = from;
    loop {
        let at = find(text, from, SHAPE)?;
        from = at + SHAPE.len();
        if !text.get(from)?.is_ascii_alphanumeric() {
            return Some(at);
        }
    }
}

fn property<'a>(shape: &'a [u8], name: &str) -> Option<(&'a [u8], &'a [u8])> {
    let at = find(shape, 0, format!("{{\\sn {name}}}").as_bytes())?;
    let open = shape.get(..at)?.iter().rposition(|byte| *byte == b'{')?;
    let whole = group(shape, open).filter(|held| held.starts_with(b"{\\sp"))?;
    let value = group(whole, find(whole, 0, b"{\\sv")?)?;
    let inner = value.get(4..value.len().checked_sub(1)?)?;
    Some((whole, inner.trim_ascii()))
}

fn number(shape: &[u8], name: &str) -> Option<f32> {
    let (_, value) = property(shape, name)?;
    std::str::from_utf8(value).ok()?.parse().ok()
}

fn picture(value: &[u8]) -> Option<Vec<u8>> {
    let held = group(value, find(value, 0, b"{\\pict")?)?;
    let end = held.len().checked_sub(1)?;
    let mut digits = Vec::new();
    let mut at = 1;
    while at < end {
        match held.get(at)? {
            b'{' => at += group(held, at)?.len(),
            b'\\' => {
                let word = held.get(at + 1..end)?;
                let long = word
                    .iter()
                    .position(|byte| !byte.is_ascii_alphanumeric() && *byte != b'-');
                at += 1 + long?.max(1);
            }
            byte => {
                if let Some(digit) = char::from(*byte).to_digit(16) {
                    digits.push(u8::try_from(digit).ok()?);
                }
                at += 1;
            }
        }
    }
    let bytes = digits
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[high, low]| high << 4 | low);
    Some(bytes.collect())
}

fn plain(value: &[u8]) -> String {
    let text = String::from_utf8_lossy(value);
    let mut parts = text.split("\\u");
    let mut units: Vec<u16> = parts.next().unwrap_or_default().encode_utf16().collect();
    for part in parts {
        let long = part
            .find(|one: char| !one.is_ascii_digit() && one != '-')
            .unwrap_or(part.len());
        let (code, rest) = part.split_at(long);
        if let Ok(code) = code.parse::<i32>() {
            units.push((code & 0xffff) as u16);
        }
        units.extend(rest.chars().skip(1).collect::<String>().encode_utf16());
    }
    String::from_utf16_lossy(&units).replace('\\', "")
}

fn kept(shape: &[u8]) -> Option<Kept> {
    let kind = number(shape, "shapeType")? as u32;
    let photo = property(shape, "pib").and_then(|(_, value)| picture(value));
    let what = match photo.filter(|_| kind == PHOTO) {
        Some(bytes) if matches!(bytes.get(..3)?, [0x89, b'P', b'N'] | [0xff, 0xd8, 0xff]) => {
            let side = |name| number(shape, name).unwrap_or_default() / 65536.0;
            let crop = [
                "cropFromLeft",
                "cropFromTop",
                "cropFromRight",
                "cropFromBottom",
            ];
            What::Photo {
                bytes,
                crop: crop.map(side),
            }
        }
        _ if KNOWN.contains(&kind) => return None,
        _ => What::Drawing(KINDS.iter().find(|(_, one)| *one == kind)?.0),
    };
    let line = number(shape, "fLine").unwrap_or(1.0) != 0.0;
    let alt = property(shape, "wzDescription").map(|(_, value)| plain(value));
    Some(Kept {
        what,
        alt: alt.unwrap_or_default(),
        line: line.then(|| {
            let wide = number(shape, "lineWidth").map_or(0.75, |wide| wide / POINT);
            let [red, green, blue, _] =
                (number(shape, "lineColor").unwrap_or_default() as u32).to_le_bytes();
            (Rgb(red, green, blue), wide)
        }),
    })
}

fn marked(shape: &[u8], index: usize) -> Option<Vec<u8>> {
    let from = find(shape, 0, b"{\\*\\shpinst")?;
    let inside = group(shape, from)?;
    let mut rest = inside.get(..inside.len().checked_sub(1)?)?.to_vec();
    for name in TAKEN {
        if let Some((whole, _)) = property(inside, name)
            && let Some(at) = find(&rest, 0, whole)
        {
            rest.drain(at..at + whole.len());
        }
    }
    let own = [
        ("shapeType", RECTANGLE as usize),
        ("fLine", 1),
        ("lineWidth", (WIDE * POINT) as usize),
        ("lineColor", FROM + index),
    ];
    for (name, value) in own {
        rest.extend(say(name, value).bytes());
    }
    rest.push(b'}');
    let mut out = shape.get(..from)?.to_vec();
    out.extend(rest);
    out.extend(shape.get(from + inside.len()..)?);
    Some(out)
}

pub(crate) fn framed_in(text: &[u8]) -> Option<Framed> {
    if !readable(text) {
        return None;
    }
    let mut out = Vec::new();
    let mut held = Vec::new();
    let mut from = 0;
    let mut tries = 0;
    while let Some(at) = next_shape(text, from).filter(|_| tries < TRIES) {
        tries += 1;
        out.extend(text.get(from..at)?);
        let shape = group(text, at)?;
        let nested = next_shape(shape, 1).is_some();
        let found = (!nested && held.len() < MOST)
            .then(|| Some((marked(shape, held.len())?, kept(shape)?)))
            .flatten();
        if let Some((mark, one)) = found {
            out.extend(mark);
            held.push(one);
            from = at + shape.len();
        } else {
            out.extend(SHAPE);
            from = at + SHAPE.len();
        }
    }
    out.extend(text.get(from..)?);
    (!held.is_empty()).then_some(Framed {
        bytes: out,
        kept: held,
    })
}

fn index_of(object: &InlineObject) -> Option<usize> {
    let InlineObject::Shape {
        kind: ShapeKind::Rectangle,
        stroke: Some(stroke),
        stroke_width: WIDE,
        ..
    } = object
    else {
        return None;
    };
    (colour(*stroke) as usize).checked_sub(FROM)
}

impl Framed {
    pub(crate) fn put_back(&self, document: &mut Document) {
        let mut photos = document.clone();
        let own = |object: &InlineObject| index_of(object).is_some();
        document.objects_mut(&own, &mut |object| {
            let Some(one) = index_of(object).and_then(|index| self.kept.get(index)) else {
                return;
            };
            let InlineObject::Shape {
                kind,
                w,
                h,
                float,
                stroke,
                stroke_width,
                ..
            } = object
            else {
                return;
            };
            match &one.what {
                What::Drawing(drawing) => {
                    *kind = *drawing;
                    *stroke = one.line.map(|(line, _)| line);
                    *stroke_width = one.line.map(|(_, wide)| wide).unwrap_or_default();
                    object.set_alt_text(&one.alt);
                }
                What::Photo { bytes, crop } => {
                    let ending = if bytes.starts_with(&[0xff]) {
                        "jpeg"
                    } else {
                        "png"
                    };
                    *object = InlineObject::Image {
                        media: photos.add_media(bytes.clone(), ending),
                        w: *w,
                        h: *h,
                        alt: one.alt.clone(),
                        float: float.clone(),
                        crop: *crop,
                        fx: PicFx::default(),
                        ole: None,
                    };
                }
            }
        });
        document.media = photos.media;
    }
}
