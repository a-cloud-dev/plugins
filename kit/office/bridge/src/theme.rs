use std::collections::BTreeMap;

use crate::package::Package;

const PLACES: &[&str] = &["word/theme/theme1.xml", "xl/theme/theme1.xml"];
const COLOURS: (&str, &str) = ("<a:clrScheme", "</a:clrScheme>");
const FONTS: (&str, &str) = ("<a:fontScheme", "</a:fontScheme>");

pub struct Theme {
    place: &'static str,
    text: String,
}

fn between<'a>(text: &'a str, (open, close): (&str, &str)) -> Option<&'a str> {
    let start = text.find(open)?;
    let end = start + text[start..].find(close)? + close.len();
    text.get(start..end)
}

fn values<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    text.split(name)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

fn colours(scheme: &str) -> Vec<String> {
    scheme
        .split("<a:s")
        .skip(1)
        .filter_map(|colour| {
            let found = values(colour, "lastClr=\"");
            let found = found.first().copied();
            found.or_else(|| values(colour, "val=\"").first().copied())
        })
        .map(str::to_uppercase)
        .collect()
}

fn faces(scheme: &str) -> Vec<&str> {
    scheme
        .split("<a:latin ")
        .skip(1)
        .filter_map(|font| values(font, "typeface=\"").first().copied())
        .collect()
}

fn woven(first: &str, saved: &str) -> Option<String> {
    let (held, now) = (between(first, COLOURS)?, between(saved, COLOURS)?);
    let mut text = first.to_owned();
    if colours(held) != colours(now) {
        text = text.replacen(held, now, 1);
    }
    let (held, now) = (between(first, FONTS)?, between(saved, FONTS)?);
    if faces(held) != faces(now) {
        text = text.replacen(held, now, 1);
    }
    Some(text)
}

impl Theme {
    pub fn of(bytes: &[u8]) -> Option<Self> {
        let mut package = Package::open(bytes)?;
        PLACES.iter().find_map(|place| {
            let text = String::from_utf8(package.read(place)?).ok()?;
            let own = !text.contains("r:embed") && !text.contains("r:link");
            own.then_some(Self { place, text })
        })
    }

    pub fn back_in(&self, saved: Vec<u8>) -> Vec<u8> {
        let dressed = || {
            let mut package = Package::open(&saved)?;
            let now = String::from_utf8(package.read(self.place)?).ok()?;
            let text = woven(&self.text, &now)?.into_bytes();
            package.with(&BTreeMap::from([(self.place.to_owned(), text)]))
        };
        dressed().unwrap_or(saved)
    }
}
