use pdf_pages::drawn;
use pdfcraft_content::{Op, parse};
use pdfcraft_cos::{Dict, Document, ObjRef, Object};
use std::collections::HashMap;
use std::sync::Arc;

const DEEP: usize = 12;
const CLOSE: f64 = 0.01;
const COLOURS: i64 = 3;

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

#[derive(Default)]
pub(crate) struct Colours {
    known: HashMap<ObjRef, bool>,
}

impl Colours {
    fn on_paper(&mut self, document: &Document, ops: &[Op], resources: &Dict, deep: usize) -> bool {
        let spaces = part(document, resources, b"ColorSpace");
        let drawings = part(document, resources, b"XObject");
        let mut screen = false;
        for op in ops {
            if op.is("cs") || op.is("CS") {
                let name = op.name(0).unwrap_or_default();
                let held = spaces.get(name).cloned();
                let space = held.unwrap_or_else(|| Object::Name(name.to_vec()));
                screen = is_screen_space(document, &space, 0);
            }
            let set = op.is("rg") || op.is("RG");
            let chosen = screen && ["sc", "SC", "scn", "SCN"].iter().any(|name| op.is(name));
            if (set || chosen) && is_coloured(op) {
                return true;
            }
            let drawing = op.name(0).filter(|_| op.is("Do"));
            let drawing = drawing.and_then(|name| drawings.get(name));
            if drawing.is_some_and(|held| self.is_in(document, held, resources, deep)) {
                return true;
            }
        }
        false
    }

    fn is_in(&mut self, document: &Document, held: &Object, outer: &Dict, deep: usize) -> bool {
        let at = match held {
            Object::Ref(at) => Some(*at),
            _ => None,
        };
        if let Some(known) = at.and_then(|at| self.known.get(&at)) {
            return *known;
        }
        let found = match &*document.resolve(held) {
            Object::Stream(held) if held.dict.name(b"Subtype") == Some(b"Image") => {
                let space = held.dict.get(b"ColorSpace");
                space.is_some_and(|space| is_screen_space(document, space, 0))
            }
            Object::Stream(held) if deep < DEEP => {
                let own = part(document, &held.dict, b"Resources");
                let resources = if own.iter().next().is_some() {
                    &own
                } else {
                    outer
                };
                let data = held.decoded().unwrap_or_default();
                self.on_paper(document, &parse(&data).ops, resources, deep + 1)
            }
            _ => false,
        };
        if let Some(at) = at {
            self.known.insert(at, found);
        }
        found
    }
}

pub(crate) fn screen_pages(bytes: Arc<Vec<u8>>, password: Option<&str>) -> Option<Vec<u32>> {
    let document = Document::open_with_password(bytes, password).ok()?;
    let mut colours = Colours::default();
    let pages = pdfcraft_model::pages(&document);
    let numbered = (1..).zip(&pages).filter(|(_, page)| {
        let resources = part(&document, &page.dict, b"Resources");
        drawn(&document, &page.dict)
            .is_some_and(|held| colours.on_paper(&document, &held.parse().ops, &resources, 0))
    });
    Some(numbered.map(|(page, _)| page).collect())
}
