use std::collections::BTreeMap;

use acloud::serde_json::{Value, json};

use super::archive::Archive;
use super::paths::{joined, last, stem};
use crate::webpage::{Token, tokens};

const MOST_INDEX: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub place: String,
    pub parent: Option<String>,
    pub title: String,
    pub source: String,
    pub more: Value,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Form {
    Markdown,
    Html,
    Xml,
}

impl Form {
    pub fn name(self) -> &'static str {
        match self {
            Self::Markdown => "markdown",
            Self::Html => "html",
            Self::Xml => "xml",
        }
    }
}

fn has_end(name: &str, ends: &[&str]) -> bool {
    let name = name.to_lowercase();
    ends.iter().any(|end| name.ends_with(end))
}

fn is_hidden(name: &str) -> bool {
    name.split('/')
        .any(|part| part.starts_with('.') || part == "__MACOSX")
}

pub fn form_of(names: &[String]) -> Option<Form> {
    let any = |ends: &[&str]| {
        names
            .iter()
            .any(|name| !is_hidden(name) && has_end(name, ends))
    };
    if names.iter().any(|name| last(name) == "entities.xml") {
        return Some(Form::Xml);
    }
    if any(&["/index.html"]) || names.iter().any(|name| name == "index.html") {
        return Some(Form::Html);
    }
    if any(&[".md", ".markdown"]) {
        return Some(Form::Markdown);
    }
    any(&[".html", ".htm"]).then_some(Form::Html)
}

fn plain_title(name: &str) -> String {
    let is_mark = |mark: &str| mark.len() == 32 && mark.bytes().all(|b| b.is_ascii_hexdigit());
    match name.rsplit_once(' ') {
        Some((title, mark)) if is_mark(mark) => title.to_owned(),
        _ => name.to_owned(),
    }
}

fn at(place: &str, title: &str, source: &str) -> Found {
    Found {
        place: place.to_owned(),
        parent: None,
        title: title.trim().to_owned(),
        source: source.to_owned(),
        more: json!({}),
    }
}

fn is_cover(place: &str) -> bool {
    let name = last(place).to_lowercase();
    place.contains('/') && (name == "readme" || name == "index")
}

fn by_folder(paths: &[String]) -> Vec<Found> {
    let mut order: Vec<String> = Vec::new();
    let mut found: BTreeMap<String, Found> = BTreeMap::new();
    for path in paths {
        let own = stem(path);
        let place = if is_cover(own) {
            own.rsplit_once('/').map_or(own, |(folder, _)| folder)
        } else {
            own
        };
        let ends = place.match_indices('/').map(|(end, _)| end);
        for end in ends.chain([place.len()]) {
            let place = &place[..end];
            let title = plain_title(last(place));
            found.entry(place.to_owned()).or_insert_with(|| {
                order.push(place.to_owned());
                at(place, &title, "")
            });
        }
        if let Some(held) = found.get_mut(place).filter(|held| held.source.is_empty()) {
            held.source.clone_from(path);
        }
    }
    let all = order.into_iter().filter_map(|place| found.remove(&place));
    all.map(|one| Found {
        parent: one
            .place
            .rsplit_once('/')
            .map(|(parent, _)| parent.to_owned()),
        ..one
    })
    .collect()
}

fn by_index(index: &str, text: &str, paths: &[String]) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    let mut items: Vec<Option<String>> = Vec::new();
    let mut open: Option<usize> = None;
    for token in tokens(text) {
        match token {
            Token::Open(tag) if tag.name == "li" => items.push(None),
            Token::Close(name) if name == "li" => {
                items.pop();
            }
            Token::Open(tag) if tag.name == "a" && items.last() == Some(&None) => {
                let path = joined(index, tag.get("href"));
                let place = stem(&path).to_owned();
                let is_new = paths.contains(&path) && found.iter().all(|one| one.place != place);
                if !is_new {
                    continue;
                }
                let parent = items.iter().rev().flatten().next().cloned();
                found.push(Found {
                    parent,
                    ..at(&place, "", &path)
                });
                if let Some(item) = items.last_mut() {
                    *item = Some(place);
                }
                open = Some(found.len() - 1);
            }
            Token::Close(name) if name == "a" => open = None,
            Token::Text(text) => {
                if let Some(at) = open {
                    found[at].title.push_str(&text);
                }
            }
            _ => {}
        }
    }
    for path in paths.iter().filter(|path| *path != index) {
        if found.iter().all(|one| &one.source != path) {
            let place = stem(path);
            found.push(at(place, &plain_title(last(place)), path));
        }
    }
    for one in &mut found {
        one.title = one.title.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    found
}

pub fn pages(archive: &mut Archive, form: Form) -> Vec<Found> {
    let ends: &[&str] = match form {
        Form::Markdown => &[".md", ".markdown"],
        _ => &[".html", ".htm"],
    };
    let names = archive.names();
    let wanted = |name: &String| !is_hidden(name) && has_end(name, ends);
    let paths: Vec<String> = names.into_iter().filter(wanted).collect();
    let index = paths
        .iter()
        .filter(|path| last(path).eq_ignore_ascii_case("index.html"))
        .min_by_key(|path| path.matches('/').count())
        .cloned();
    let text = index
        .as_ref()
        .and_then(|index| archive.text(index, MOST_INDEX));
    match (index, text) {
        (Some(index), Some(text)) if form == Form::Html => by_index(&index, &text, &paths),
        _ => by_folder(&paths),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(found: &[Found]) -> Vec<String> {
        let line = |one: &Found| {
            let parent = one.parent.as_deref().unwrap_or("-");
            format!("{parent} > {} ({})", one.title, one.source)
        };
        found.iter().map(line).collect()
    }

    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn folders_become_the_pages_above() {
        let paths = owned(&[
            "Home.md",
            "Home/Plan.md",
            "Notes/Old/README.md",
            "Notes/a b.md",
        ]);
        let expected = [
            "- > Home (Home.md)",
            "Home > Plan (Home/Plan.md)",
            "- > Notes ()",
            "Notes > Old (Notes/Old/README.md)",
            "Notes > a b (Notes/a b.md)",
        ];
        assert_eq!(lines(&by_folder(&paths)), expected);
        let marked = owned(&["Plan 0123456789abcdef0123456789abcdef.md"]);
        assert_eq!(by_folder(&marked)[0].title, "Plan");
    }

    #[test]
    fn the_index_of_a_web_export_gives_the_tree() {
        let index = r#"<div>Space<ul><li><a href="Home_1.html">Harbour home</a><img src="x"><ul>
            <li><a href="Plan_2.html">Berth &amp; plan</a></li></ul></li><li><a href="https://example.org">x</a></li></ul></div>"#;
        let paths = owned(&[
            "HAR/index.html",
            "HAR/Home_1.html",
            "HAR/Plan_2.html",
            "HAR/Lost_3.html",
        ]);
        let expected = [
            "- > Harbour home (HAR/Home_1.html)",
            "HAR/Home_1 > Berth & plan (HAR/Plan_2.html)",
            "- > Lost_3 (HAR/Lost_3.html)",
        ];
        assert_eq!(lines(&by_index("HAR/index.html", index, &paths)), expected);
    }

    #[test]
    fn the_kind_of_an_archive_is_seen_in_its_names() {
        assert_eq!(
            form_of(&owned(&["entities.xml", "a.html"])),
            Some(Form::Xml)
        );
        assert_eq!(form_of(&owned(&["K/index.html"])), Some(Form::Html));
        assert_eq!(form_of(&owned(&["a.md", "b.html"])), Some(Form::Markdown));
        assert_eq!(form_of(&owned(&["__MACOSX/a.md", "x.txt"])), None);
    }
}
