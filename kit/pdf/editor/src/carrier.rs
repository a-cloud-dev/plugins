use crate::desk::Desk;
use pdfcraft_content::{Op, Pieces};
use pdfcraft_cos::{DecodeBudget, Dict, Document, Object, SaveOptions, Stream, write_full};
use pdfcraft_engine::Edit;
use std::ops::Range;
use std::sync::Arc;

pub(crate) fn drawn(document: &Document, page: &Dict) -> Option<Pieces> {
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

pub(crate) type Changes = Vec<(Range<usize>, String)>;
pub(crate) type Spaces = Vec<(String, f64)>;

fn blank(name: &str, wide: f64) -> Dict {
    let mut font = Dict::new();
    font.set("Type", Object::name("Font"));
    font.set("Subtype", Object::name("TrueType"));
    font.set("BaseFont", Object::name(name));
    font.set("Encoding", Object::name("WinAnsiEncoding"));
    font.set("FirstChar", Object::Int(32));
    font.set("LastChar", Object::Int(32));
    font.set("Widths", Object::Array(vec![Object::Real(wide * 1000.0)]));
    font
}

fn with_blanks(document: &Document, sheet: &mut Dict, spaces: &Spaces) {
    let held = |dict: &Dict, name: &[u8]| {
        let found = dict.get(name).and_then(|held| document.dict(held));
        found.map_or_else(Dict::new, |held| held.clone())
    };
    let mut resources = held(sheet, b"Resources");
    let mut fonts = held(&resources, b"Font");
    for (at, (name, wide)) in spaces.iter().enumerate() {
        let free = (at..).map(|number| format!("Blank{number}"));
        let mut free = free.filter(|key| fonts.get(key.as_bytes()).is_none());
        let key = free.next().unwrap_or_default();
        fonts.set(key, Object::Dict(blank(name, *wide)));
    }
    resources.set("Font", Object::Dict(fonts));
    sheet.set("Resources", Object::Dict(resources));
}

fn alone(
    display: Arc<Vec<u8>>,
    page: usize,
    spaces: &Spaces,
    change: impl FnOnce(&[Op]) -> Changes,
) -> Option<Vec<u8>> {
    let mut document = Document::open(display).ok()?;
    if document.security().is_some() {
        return None;
    }
    let held = pdfcraft_model::pages(&document).into_iter().nth(page)?;
    if has_layers(&document, &held.dict) {
        return None;
    }
    let pieces = drawn(&document, &held.dict)?;
    let mut places = change(&pieces.parse().ops);
    if places.is_empty() && spaces.is_empty() {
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
    if !spaces.is_empty() {
        with_blanks(&document, &mut sheet, spaces);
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

impl Desk {
    pub(crate) fn redrawing(
        &self,
        page: usize,
        change: impl FnOnce(&[Op]) -> Changes,
    ) -> Result<Option<Edit>, String> {
        self.carried(page, &Spaces::new(), change)
    }

    pub(crate) fn blanks(&self, page: usize, spaces: &Spaces) -> Result<Option<Edit>, String> {
        self.carried(page, spaces, |_| Changes::new())
    }

    fn carried(
        &self,
        page: usize,
        spaces: &Spaces,
        change: impl FnOnce(&[Op]) -> Changes,
    ) -> Result<Option<Edit>, String> {
        let sheet = alone(self.document()?.display.clone(), page, spaces, change);
        Ok(sheet.map(|bytes| Edit::ReplacePages {
            pages: vec![page],
            name: "page.pdf".into(),
            bytes: Arc::new(bytes),
            src_pages: vec![0],
        }))
    }
}
