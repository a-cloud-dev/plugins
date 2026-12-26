use crate::desk::Desk;
use pdf_pages::{Changes, alone};
use pdfcraft_content::Op;
use pdfcraft_cos::{Dict, Document, Object};
use pdfcraft_engine::Edit;
use std::sync::Arc;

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
        let bytes = self.document()?.display.clone();
        let blanks = |document: &Document, sheet: &mut Dict| with_blanks(document, sheet, spaces);
        let sheet = alone(bytes, page, change, (!spaces.is_empty()).then_some(blanks));
        Ok(sheet.map(|bytes| Edit::ReplacePages {
            pages: vec![page],
            name: "page.pdf".into(),
            bytes: Arc::new(bytes),
            src_pages: vec![0],
        }))
    }
}
