use std::collections::BTreeMap;

use crate::package::Package;

const PAGES: &str = "ppt/notesSlides/notesSlide";
const NUMBER: &str = "<p:ph type=\"sldNum\"";
const END: &str = "</p:spTree>";

pub struct Numbered(bool);

fn pages(package: &Package) -> Vec<String> {
    let mut names = package.names();
    names.retain(|name| name.starts_with(PAGES));
    names
}

fn number_of(page: &str) -> &str {
    page.trim_start_matches(PAGES).trim_end_matches(".xml")
}

fn with_number(text: &str, number: &str) -> Option<String> {
    if text.contains(NUMBER) {
        return None;
    }
    let (before, after) = text.rsplit_once(END)?;
    Some(format!(
        "{before}<p:sp><p:nvSpPr><p:cNvPr id=\"4\" name=\"Slide Number Placeholder 3\"/>\
         <p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr>\
         <p:nvPr>{NUMBER} sz=\"quarter\" idx=\"5\"/></p:nvPr></p:nvSpPr><p:spPr/>\
         <p:txBody><a:bodyPr/><a:lstStyle/><a:p>\
         <a:fld id=\"{{37692957-7630-274D-9D04-6CEAA0655687}}\" type=\"slidenum\">\
         <a:rPr/><a:t>{number}</a:t></a:fld></a:p></p:txBody></p:sp>{END}{after}"
    ))
}

impl Numbered {
    pub fn of(bytes: &[u8]) -> Self {
        let held = Package::open(bytes).is_some_and(|mut package| {
            pages(&package).iter().any(|name| {
                let page = package.read(name).unwrap_or_default();
                String::from_utf8_lossy(&page).contains(NUMBER)
            })
        });
        Self(held)
    }

    pub fn back_in(&self, saved: Vec<u8>) -> Vec<u8> {
        let numbered = || {
            let mut package = Package::open(&saved)?;
            let mut changed = BTreeMap::new();
            for name in pages(&package) {
                let text = String::from_utf8(package.read(&name)?).ok()?;
                if let Some(text) = with_number(&text, number_of(&name)) {
                    changed.insert(name, text.into_bytes());
                }
            }
            package.with(&changed)
        };
        self.0.then(numbered).flatten().unwrap_or(saved)
    }
}
