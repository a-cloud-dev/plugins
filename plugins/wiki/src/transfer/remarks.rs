use std::collections::BTreeMap;

use acloud::prelude::*;

use super::entities::Object;

const MOST_REMARKS: usize = 50_000;
const MOST_NAME: usize = 80;
const MOST_THREAD: usize = 1000;
const QUOTE: &str = "inline-original-selection";
const STATUS: &str = "status";

#[data]
#[derive(Clone, Default)]
struct Raw {
    page: String,
    parent: String,
    person: String,
    at: String,
}

#[data]
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Remark {
    pub id: String,
    pub root: String,
    pub page: String,
    pub person: String,
    pub at: String,
    pub source: String,
    pub quote: String,
    pub is_resolved: bool,
}

#[data]
#[derive(Default)]
pub struct Talk {
    raw: BTreeMap<String, Raw>,
    quotes: BTreeMap<String, String>,
    resolved: BTreeMap<String, bool>,
    pub people: BTreeMap<String, String>,
    pub is_cut: bool,
}

fn first(object: &Object, names: &[&str]) -> String {
    let mut found = names.iter().map(|name| object.get(name));
    found.find(|text| !text.is_empty()).unwrap_or_default()
}

impl Talk {
    pub fn learn(&mut self, object: &Object) {
        match object.class.as_str() {
            "Comment" if object.is_current() => self.learn_remark(object),
            "ContentProperty" => {
                let content = object.get("content");
                match object.get("name").as_str() {
                    QUOTE => {
                        self.quotes.insert(content, object.get("stringValue"));
                    }
                    STATUS => {
                        let is_resolved = object.get("stringValue") == "resolved";
                        self.resolved.insert(content, is_resolved);
                    }
                    _ => {}
                }
            }
            "ConfluenceUserImpl" => {
                let name = object.get("name").chars().take(MOST_NAME).collect();
                self.people.insert(object.get("key"), name);
            }
            _ => {}
        }
    }

    fn learn_remark(&mut self, object: &Object) {
        if self.raw.len() >= MOST_REMARKS {
            self.is_cut = true;
            return;
        }
        let raw = Raw {
            page: first(object, &["containerContent", "page", "owner"]),
            parent: object.get("parent"),
            person: first(object, &["creator", "creatorName"]),
            at: object.moment("creationDate"),
        };
        self.raw.insert(object.get("id"), raw);
    }

    fn root_of(&self, id: &str) -> String {
        let mut root = id;
        for _ in 0..MOST_THREAD {
            match self.raw.get(root) {
                Some(raw) if self.raw.contains_key(&raw.parent) => root = &raw.parent,
                _ => break,
            }
        }
        root.to_owned()
    }

    pub fn remarks(&self, bodies: &BTreeMap<String, (u64, u64)>) -> Vec<Remark> {
        let mut all: Vec<Remark> = self
            .raw
            .iter()
            .filter_map(|(id, raw)| {
                let (at, length) = bodies.get(id)?;
                let root = self.root_of(id);
                Some(Remark {
                    id: id.clone(),
                    page: self.raw[&root].page.clone(),
                    root,
                    person: raw.person.clone(),
                    at: raw.at.clone(),
                    source: format!("{at}:{length}"),
                    quote: self.quotes.get(id).cloned().unwrap_or_default(),
                    is_resolved: self.resolved.get(id).copied().unwrap_or(false),
                })
            })
            .collect();
        all.sort_by_cached_key(|one| {
            let start = self.raw[&one.root].at.clone();
            let is_reply = one.id != one.root;
            let place = (one.page.clone(), start, one.root.clone());
            (place, is_reply, one.at.clone(), one.id.clone())
        });
        all
    }
}

pub fn name_of(people: &BTreeMap<String, String>, person: &str) -> String {
    let name = people.get(person).map_or(person, String::as_str);
    let is_code = name.contains(':') || (name.len() >= 24 && !name.contains(['.', ' ', '@']));
    let name = name.split('@').next().unwrap_or_default();
    if is_code {
        String::new()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_mail_addresses_are_never_shown_as_names() {
        let people = BTreeMap::from([
            ("k1".to_owned(), "mara.lind".to_owned()),
            ("k2".to_owned(), "tom@example.com".to_owned()),
            ("k3".to_owned(), "557058:0f1e2d3c-aaaa".to_owned()),
        ]);
        let shown = ["k1", "k2", "k3", "2c9d8a7b6f5e4d3c2b1a09f8e7d6c5b4"];
        let shown = shown.map(|key| name_of(&people, key));
        assert_eq!(shown, ["mara.lind", "tom", "", ""]);
    }

    #[test]
    fn answers_to_answers_belong_to_the_first_comment() {
        let raw = |parent: &str, at: &str| Raw {
            page: if parent.is_empty() { "p" } else { "" }.to_owned(),
            parent: parent.to_owned(),
            at: at.to_owned(),
            ..Raw::default()
        };
        let mut talk = Talk::default();
        for (id, parent, at) in [
            ("3", "2", "2024-01-03"),
            ("2", "1", "2024-01-02"),
            ("1", "", "2024-01-01"),
            ("0", "", "2024-02-01"),
            ("8", "9", "2024-01-05"),
            ("9", "8", "2024-01-04"),
        ] {
            talk.raw.insert(id.to_owned(), raw(parent, at));
        }
        let bodies = talk.raw.keys().map(|id| (id.clone(), (0, 1))).collect();
        let found = talk.remarks(&bodies);
        let on_page = found.iter().filter(|one| one.page == "p");
        let order: Vec<(&str, &str)> = on_page
            .map(|one| (one.id.as_str(), one.root.as_str()))
            .collect();
        assert_eq!(order, [("1", "1"), ("2", "1"), ("3", "1"), ("0", "0")]);
    }
}
