use pdfcraft_content::{Op, Pieces};
use pdfcraft_cos::{DecodeBudget, Dict, Document, Object, SaveOptions, Stream, write_full};
use std::ops::Range;
use std::sync::Arc;

pub type Changes = Vec<(Range<usize>, String)>;

const LIGATURE: usize = 3;

pub fn drawn(document: &Document, page: &Dict) -> Option<Pieces> {
    let held = page.get(b"Contents")?;
    let parts = DecodeBudget::page().decode_contents(document, held);
    let parts: Result<Vec<Vec<u8>>, _> = parts.into_iter().collect();
    Some(Pieces::join(&parts.ok()?))
}

fn has_layers(document: &Document, page: &Dict) -> bool {
    let held = page
        .get(b"Resources")
        .and_then(|held| document.dict(held))
        .and_then(|held| document.dict(held.get(b"Properties")?));
    held.is_some_and(|held| held.iter().next().is_some())
}

pub fn alone(
    bytes: Arc<Vec<u8>>,
    page: usize,
    change: impl FnOnce(&[Op]) -> Changes,
    finish: Option<impl FnOnce(&Document, &mut Dict)>,
) -> Option<Vec<u8>> {
    let mut document = Document::open(bytes).ok()?;
    if document.security().is_some() {
        return None;
    }
    let held = pdfcraft_model::pages(&document).into_iter().nth(page)?;
    if has_layers(&document, &held.dict) {
        return None;
    }
    let pieces = drawn(&document, &held.dict)?;
    let mut places = change(&pieces.parse().ops);
    if places.is_empty() && finish.is_none() {
        return None;
    }
    places.sort_by_key(|(at, _)| std::cmp::Reverse(at.start));
    let mut data = pieces.data().to_vec();
    for (at, text) in places {
        data.splice(at, text.into_bytes());
    }
    let content = document.add(Object::Stream(Stream::flate(Dict::new(), &data)));
    let mut sheet = held.dict;
    sheet.set("Contents", Object::Ref(content));
    sheet.remove(b"Annots");
    sheet.remove(b"StructParents");
    if let Some(finish) = finish {
        finish(&document, &mut sheet);
    }
    let mut root = Dict::new();
    root.set("Type", Object::name("Pages"));
    root.set("Count", Object::Int(1));
    root.set("Kids", Object::Array(vec![Object::Ref(held.obj)]));
    let root = document.add(Object::Dict(root));
    sheet.set("Parent", Object::Ref(root));
    document.set(held.obj, Object::Dict(sheet));
    let mut catalog = Dict::new();
    catalog.set("Type", Object::name("Catalog"));
    catalog.set("Pages", Object::Ref(root));
    let catalog = document.add(Object::Dict(catalog));
    document.trailer_mut().set("Root", Object::Ref(catalog));
    write_full(&document, &SaveOptions::default()).ok()
}

fn is_whole_line(op: &Op) -> bool {
    let told = op.operands.iter().find_map(|held| match held {
        Object::Dict(held) => held.get(b"ActualText"),
        _ => None,
    });
    let text = told.and_then(|held| match held {
        Object::String(held) => Some(held.to_text()),
        _ => None,
    });
    op.is("BDC") && text.is_some_and(|text| text.chars().count() > LIGATURE)
}

pub(crate) fn letter_by_letter(bytes: Arc<Vec<u8>>, page: usize) -> Option<Vec<u8>> {
    let bare = |ops: &[Op]| {
        let lines = ops.iter().filter(|op| is_whole_line(op));
        lines
            .map(|op| (op.span.clone(), "/Span BMC".to_owned()))
            .collect()
    };
    alone(bytes, page, bare, None::<fn(&Document, &mut Dict)>)
}
