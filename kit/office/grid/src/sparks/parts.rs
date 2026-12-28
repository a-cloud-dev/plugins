use std::collections::BTreeMap;

use office_bridge::Package;

use crate::cropped::{attribute, target};

pub(super) const KEPT: [&str; 4] = ["lineWeight", "dateAxis", "displayXAxis", "rightToLeft"];
const BOOK: &str = "xl/workbook.xml";
const LINKS: &str = "xl/_rels/workbook.xml.rels";
const GROUP: &str = ":sparklineGroup";
const DATES: &str = "xm:f";
const SIGNS: [(&str, &str); 7] = [
    ("&#10;", "\n"),
    ("&#xA;", "\n"),
    ("&lt;", "<"),
    ("&gt;", ">"),
    ("&quot;", "\""),
    ("&apos;", "'"),
    ("&amp;", "&"),
];

pub(super) struct Told<'a> {
    prefix: &'a str,
    tag: &'a str,
    inside: &'a str,
}

pub(crate) fn plain(text: &str) -> String {
    let start = text.to_owned();
    SIGNS
        .iter()
        .fold(start, |text, (from, to)| text.replace(from, to))
}

pub(crate) fn escaped(text: &str) -> String {
    let start = text.to_owned();
    let signs = SIGNS.iter().rev().filter(|(to, _)| *to != "&#xA;");
    signs.fold(start, |text, (to, from)| text.replace(from, to))
}

fn between<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(&format!("<{name}>"))?;
    Some(rest.split_once(&format!("</{name}>"))?.0)
}

pub(crate) fn sheets(package: &mut Package) -> Option<Vec<(String, String)>> {
    let mut read = |name: &str| String::from_utf8(package.read(name)?).ok();
    let (book, links) = (read(BOOK)?, read(LINKS)?);
    let all = book.split("<sheet ").skip(1).filter_map(|rest| {
        let tag = format!(" {}", rest.split_once('>')?.0);
        let (_, name) = attribute(&tag, "name")?;
        let (_, id) = attribute(&tag, "r:id")?;
        let part = target(&links, id)?;
        let part = if part.starts_with("xl/") {
            part
        } else {
            format!("xl/{part}")
        };
        Some((plain(name), part))
    });
    Some(all.collect())
}

fn group(text: &str, at: usize) -> Option<(usize, Told<'_>)> {
    let start = text[..at].rfind('<')?;
    let prefix = &text[start + 1..at];
    let is_name = prefix.chars().all(|sign| sign.is_ascii_alphanumeric());
    let rest = &text[at + GROUP.len()..];
    if !is_name || !rest.starts_with(|sign: char| sign.is_whitespace() || sign == '>') {
        return None;
    }
    let (tag, rest) = rest.split_once('>')?;
    let (inside, _) = rest.split_once(&format!("</{prefix}{GROUP}>"))?;
    let told = Told {
        prefix,
        tag,
        inside,
    };
    Some((at + GROUP.len(), told))
}

pub(super) fn groups(text: &str) -> impl Iterator<Item = (usize, Told<'_>)> {
    let all = text.match_indices(GROUP);
    all.filter_map(|(at, _)| group(text, at))
}

impl Told<'_> {
    pub(super) fn attribute(&self, name: &str) -> Option<String> {
        attribute(self.tag, name).map(|(_, value)| value.to_owned())
    }

    pub(super) fn is_on(&self, name: &str) -> bool {
        let value = self.attribute(name);
        value.is_some_and(|value| ["1", "true", "on"].contains(&value.as_str()))
    }

    pub(super) fn color(&self, name: &str) -> Option<String> {
        let (_, rest) = self
            .inside
            .split_once(&format!("<{}:{name} ", self.prefix))?;
        let (attributes, _) = rest.split_once('>')?;
        Some(attributes.trim_end_matches('/').trim().to_owned())
    }

    pub(super) fn dates(&self) -> Option<String> {
        let members = format!("<{}:sparklines", self.prefix);
        let (before, _) = self.inside.split_once(&members)?;
        between(before, DATES).map(str::to_owned)
    }

    pub(super) fn cells(&self) -> impl Iterator<Item = &str> {
        let all = self.inside.split("<xm:sqref>").skip(1);
        all.filter_map(|rest| rest.split('<').next()).map(str::trim)
    }
}

pub(super) struct Added {
    pub attributes: String,
    pub colors: String,
    pub dates: Option<String>,
}

pub(super) fn with(text: &str, added: &[Added]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for ((at, told), added) in groups(text).zip(added) {
        out.push_str(&text[from..at]);
        out.push_str(&added.attributes);
        from = at;
        let members = format!("<{}:sparklines", told.prefix);
        if let Some(step) = text[at..].find(&members) {
            out.push_str(&text[at..at + step]);
            out.push_str(&added.colors.replace("<c", &format!("<{}:c", told.prefix)));
            if let Some(dates) = &added.dates {
                out.push_str(&format!("<{DATES}>{dates}</{DATES}>"));
            }
            from = at + step;
        }
    }
    out.push_str(&text[from..]);
    out
}

pub(super) fn changed(saved: &[u8], added: &BTreeMap<String, Vec<Added>>) -> Option<Vec<u8>> {
    let mut package = Package::open(saved)?;
    let mut changed = BTreeMap::new();
    for (name, part) in sheets(&mut package)? {
        let Some(added) = added.get(&name) else {
            continue;
        };
        let text = String::from_utf8(package.read(&part)?).ok()?;
        changed.insert(part, with(&text, added).into_bytes());
    }
    package.with(&changed)
}
