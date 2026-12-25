use pdf_pages::drawn;
use pdfcraft_content::{Op, parse};
use pdfcraft_cos::{Dict, Document, ObjRef, Object};
use std::collections::HashMap;
use std::sync::Arc;

const DEEP: usize = 12;
const CLOSE: f64 = 0.01;
const COLOURS: i64 = 3;
const HEAVY: f64 = 3.0;
pub(crate) const TINY: f64 = 5.0;

fn part(document: &Document, held: &Dict, name: &[u8]) -> Dict {
    let found = held.get(name).and_then(|held| document.dict(held));
    found.map_or_else(Dict::new, |held| held.clone())
}

fn is_screen_space(document: &Document, space: &Object, deep: usize) -> bool {
    match &*document.resolve(space) {
        Object::Name(name) => matches!(name.as_slice(), b"DeviceRGB" | b"CalRGB" | b"RGB"),
        Object::Array(held) => {
            let kind = held.first().map(|held| document.resolve(held));
            let kind = kind
                .as_deref()
                .and_then(Object::as_name)
                .unwrap_or_default();
            let Some(second) = held.get(1).filter(|_| deep < DEEP) else {
                return kind == b"DeviceRGB";
            };
            match kind {
                b"CalRGB" | b"Lab" => true,
                b"Indexed" | b"I" => is_screen_space(document, second, deep + 1),
                b"ICCBased" => match &*document.resolve(second) {
                    Object::Stream(held) => {
                        let count = held.dict.get(b"N").map(|held| document.resolve(held));
                        count.and_then(|held| held.as_int()) == Some(COLOURS)
                    }
                    _ => false,
                },
                _ => false,
            }
        }
        _ => false,
    }
}

fn is_coloured(op: &Op) -> bool {
    let parts: Vec<f64> = op.operands.iter().filter_map(Object::as_f64).collect();
    let [red, green, blue] = parts[..] else {
        return false;
    };
    (red - green).abs() > CLOSE || (green - blue).abs() > CLOSE
}

fn ink(op: &Op) -> f64 {
    let parts: Vec<f64> = op.operands.iter().filter_map(Object::as_f64).collect();
    if let [_, _, _, _] = parts[..] {
        parts.iter().sum()
    } else {
        0.0
    }
}

fn shrinking(parts: &[f64]) -> f64 {
    let [a, b, c, d, ..] = *parts else {
        return 1.0;
    };
    let (squares, flat) = (a * a + b * b + c * c + d * d, a * d - b * c);
    let spread = (squares * squares - 4.0 * flat * flat).max(0.0).sqrt();
    ((squares - spread) / 2.0).max(0.0).sqrt()
}

fn numbers(op: &Op) -> Vec<f64> {
    op.operands.iter().filter_map(Object::as_f64).collect()
}

#[derive(Clone, Copy)]
struct Seen {
    screen: bool,
    ink: f64,
    smallest: f64,
}

impl Seen {
    const NOTHING: Self = Self {
        screen: false,
        ink: 0.0,
        smallest: f64::INFINITY,
    };

    fn with(self, more: Self, scale: f64) -> Self {
        Self {
            screen: self.screen || more.screen,
            ink: self.ink.max(more.ink),
            smallest: self.smallest.min(more.smallest * scale),
        }
    }
}

#[derive(Clone, Copy)]
struct Pen {
    scale: f64,
    size: f64,
}

struct Walk<'a> {
    document: &'a Document,
    known: HashMap<ObjRef, Seen>,
}

impl Walk<'_> {
    fn on_paper(&mut self, ops: &[Op], resources: &Dict, deep: usize) -> Seen {
        let spaces = part(self.document, resources, b"ColorSpace");
        let drawings = part(self.document, resources, b"XObject");
        let (mut seen, mut screen, mut inks) = (Seen::NOTHING, false, false);
        let (mut pen, mut written) = (
            Pen {
                scale: 1.0,
                size: 0.0,
            },
            1.0,
        );
        let mut kept = Vec::new();
        for op in ops {
            match &*op.op {
                b"q" => kept.push(pen),
                b"Q" => pen = kept.pop().unwrap_or(pen),
                b"cm" => pen.scale *= shrinking(&numbers(op)),
                b"BT" => written = 1.0,
                b"Tm" => written = shrinking(&numbers(op)),
                b"Tf" => pen.size = numbers(op).last().map_or(0.0, |size| size.abs()),
                b"Tj" | b"TJ" | b"'" | b"\"" => {
                    seen.smallest = seen.smallest.min(pen.size * pen.scale * written);
                }
                b"cs" | b"CS" => {
                    let name = op.name(0).unwrap_or_default();
                    let held = spaces.get(name).cloned();
                    let space = held.unwrap_or_else(|| Object::Name(name.to_vec()));
                    screen = is_screen_space(self.document, &space, 0);
                    inks = self.document.resolve(&space).as_name() == Some(b"DeviceCMYK");
                }
                b"rg" | b"RG" => seen.screen |= is_coloured(op),
                b"k" | b"K" => seen.ink = seen.ink.max(ink(op)),
                b"sc" | b"SC" | b"scn" | b"SCN" if screen => seen.screen |= is_coloured(op),
                b"sc" | b"SC" | b"scn" | b"SCN" if inks => seen.ink = seen.ink.max(ink(op)),
                b"Do" => {
                    if let Some(held) = op.name(0).and_then(|name| drawings.get(name)) {
                        seen = seen.with(self.within(held, resources, deep), pen.scale);
                    }
                }
                _ => {}
            }
        }
        seen
    }

    fn within(&mut self, held: &Object, outer: &Dict, deep: usize) -> Seen {
        let at = match held {
            Object::Ref(at) => Some(*at),
            _ => None,
        };
        if let Some(known) = at.and_then(|at| self.known.get(&at)) {
            return *known;
        }
        let seen = self.drawn(held, outer, deep);
        if let Some(at) = at {
            self.known.insert(at, seen);
        }
        seen
    }

    fn drawn(&mut self, held: &Object, outer: &Dict, deep: usize) -> Seen {
        let held = self.document.resolve(held);
        let Object::Stream(held) = &*held else {
            return Seen::NOTHING;
        };
        if held.dict.name(b"Subtype") == Some(b"Image") {
            let space = held.dict.get(b"ColorSpace");
            let screen = space.is_some_and(|space| is_screen_space(self.document, space, 0));
            return Seen {
                screen,
                ..Seen::NOTHING
            };
        }
        if deep >= DEEP {
            return Seen::NOTHING;
        }
        let own = part(self.document, &held.dict, b"Resources");
        let resources = if own.iter().next().is_some() {
            &own
        } else {
            outer
        };
        let data = held.decoded().unwrap_or_default();
        let seen = self.on_paper(&parse(&data).ops, resources, deep + 1);
        let matrix = held.dict.get(b"Matrix");
        let matrix = matrix.map(|held| self.document.resolve(held));
        let matrix = match matrix.as_deref() {
            Some(Object::Array(parts)) => parts.iter().filter_map(Object::as_f64).collect(),
            _ => Vec::new(),
        };
        Seen::NOTHING.with(seen, shrinking(&matrix))
    }
}

pub(crate) struct Paper {
    pub(crate) screen: Vec<u32>,
    pub(crate) heavy: Vec<u32>,
    pub(crate) small: Vec<u32>,
}

pub(crate) fn on_paper(bytes: Arc<Vec<u8>>, password: Option<&str>) -> Option<Paper> {
    let document = &Document::open_with_password(bytes, password).ok()?;
    let mut walk = Walk {
        document,
        known: HashMap::new(),
    };
    let mut told = Paper {
        screen: Vec::new(),
        heavy: Vec::new(),
        small: Vec::new(),
    };
    for (number, page) in (1..).zip(&pdfcraft_model::pages(document)) {
        let resources = part(document, &page.dict, b"Resources");
        let Some(held) = drawn(document, &page.dict) else {
            continue;
        };
        let seen = walk.on_paper(&held.parse().ops, &resources, 0);
        for (is_so, pages) in [
            (seen.screen, &mut told.screen),
            (seen.ink > HEAVY, &mut told.heavy),
            (seen.smallest < TINY, &mut told.small),
        ] {
            if is_so {
                pages.push(number);
            }
        }
    }
    Some(told)
}
