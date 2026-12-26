use std::collections::{BTreeMap, BTreeSet};
use std::io::BufRead;

use acloud::prelude::*;
use acloud::serde_json::json;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use super::locks::{self, Locks};
use super::olds::Olds;
use super::remarks::{Remark, Talk};
use super::survey::Found;
use crate::webpage::decode;

#[data]
#[derive(Clone, Default)]
pub struct PageFact {
    title: String,
    parent: String,
    position: i64,
    #[serde(default)]
    posted: Option<String>,
}

#[data]
#[derive(Clone, Default)]
pub struct FileFact {
    page: String,
    name: String,
    media_type: String,
    path: String,
}

#[data]
#[derive(Default)]
pub struct Facts {
    pub at: u64,
    pages: BTreeMap<String, PageFact>,
    bodies: BTreeMap<String, (u64, u64)>,
    files: Vec<FileFact>,
    labels: BTreeMap<String, String>,
    tags: Vec<(String, String)>,
    #[serde(default)]
    locks: Locks,
    #[serde(default)]
    olds: Olds,
    #[serde(default)]
    pub talk: Talk,
}

#[derive(Default)]
pub struct Object {
    pub class: String,
    fields: BTreeMap<String, String>,
    body: Option<(u64, u64)>,
    field: String,
    depth: usize,
}

fn named(tag: &BytesStart, name: &str) -> String {
    let found = tag.try_get_attribute(name).ok().flatten();
    found.map_or_else(String::new, |one| decode(&one.value))
}

impl Object {
    fn opens(&mut self, tag: &BytesStart) {
        self.depth += 1;
        if self.depth == 1 {
            self.field = match tag.name().as_ref() {
                "id" | "property" => named(tag, "name"),
                _ => String::new(),
            };
        }
    }

    fn says(&mut self, text: &str) {
        let is_told = self.depth > 0 && !self.field.is_empty() && !self.is_body();
        if is_told {
            let held = self.fields.entry(self.field.clone()).or_default();
            held.push_str(text);
        }
    }

    fn is_body(&self) -> bool {
        self.class == "BodyContent" && self.field == "body"
    }

    fn quotes(&mut self, text: &str, (before, after): (u64, u64)) {
        if self.is_body() {
            let first = self.body.map_or(before, |(first, _)| first);
            self.body = Some((first, after - first));
        } else {
            self.says(text);
        }
    }

    pub fn get(&self, name: &str) -> String {
        self.fields
            .get(name)
            .map_or_else(String::new, |text| text.trim().to_owned())
    }

    pub fn first(&self, names: &[&str]) -> String {
        let mut found = names.iter().map(|name| self.get(name));
        found.find(|text| !text.is_empty()).unwrap_or_default()
    }

    pub fn moment(&self, name: &str) -> String {
        let text = self.get(name);
        let whole = text.split('.').next().unwrap_or_default();
        format!("{}Z", whole.replace(' ', "T"))
    }

    pub fn is_current(&self) -> bool {
        let state = self.get("contentStatus");
        let is_old =
            !self.get("originalVersion").is_empty() || !self.get("originalVersionId").is_empty();
        !is_old && (state.is_empty() || state == "current")
    }
}

impl Facts {
    fn learn(&mut self, object: &Object) {
        let id = object.get("id");
        match object.class.as_str() {
            "Page" | "BlogPost" if object.is_current() => {
                let fact = PageFact {
                    title: object.get("title"),
                    parent: object.get("parent"),
                    position: object.get("position").parse().unwrap_or(i64::MAX),
                    posted: (object.class == "BlogPost").then(|| object.moment("creationDate")),
                };
                self.pages.insert(id, fact);
            }
            "Page" | "BlogPost" => self.olds.learn(object),
            "BodyContent" => {
                if let Some(range) = object.body {
                    self.bodies.insert(object.get("content"), range);
                }
            }
            "Attachment" if object.is_current() => self.learn_file(&id, object),
            "Label" if matches!(object.get("namespace").as_str(), "" | "global") => {
                self.labels.insert(id, object.get("name"));
            }
            "Labelling" => {
                let content = [object.get("content"), object.get("labelable")];
                let content = content.into_iter().find(|id| !id.is_empty());
                self.tags
                    .extend(content.map(|content| (content, object.get("label"))));
            }
            "ContentPermissionSet" => locks::learn(&mut self.locks, object),
            _ => self.talk.learn(object),
        }
    }

    pub fn remarks(&self) -> Vec<Remark> {
        self.talk.remarks(&self.bodies)
    }

    fn learn_file(&mut self, id: &str, object: &Object) {
        let page = object.first(&["containerContent", "content"]);
        let version = object.first(&["version", "attachmentVersion"]);
        let version = if version.is_empty() { "1" } else { &version };
        self.files.push(FileFact {
            path: format!("attachments/{page}/{id}/{version}"),
            name: object.first(&["title", "fileName"]),
            media_type: object.get("contentType"),
            page,
        });
    }

    pub fn scan(&mut self, from: impl BufRead, most: u64) -> Option<bool> {
        let start = self.at;
        let mut reader = Reader::from_reader(from);
        reader.config_mut().check_end_names = false;
        reader.config_mut().allow_unmatched_ends = true;
        let mut buffer = Vec::new();
        let mut open: Option<Object> = None;
        loop {
            buffer.clear();
            let before = start + reader.buffer_position();
            let event = reader.read_event_into(&mut buffer).ok()?;
            let after = start + reader.buffer_position();
            match (event, &mut open) {
                (Event::Eof, None) => return Some(true),
                (Event::Eof, Some(_)) => return None,
                (Event::Start(tag), None) if tag.name().as_ref() == "object" => {
                    open = Some(Object {
                        class: named(&tag, "class"),
                        ..Object::default()
                    });
                }
                (Event::Start(tag), Some(object)) => object.opens(&tag),
                (Event::Text(text), Some(object)) => {
                    object.says(&decode(&text));
                }
                (Event::GeneralRef(name), Some(object)) => {
                    object.says(&decode(&format!("&{};", &*name)));
                }
                (Event::CData(text), Some(object)) => object.quotes(&text, (before, after)),
                (Event::End(_), Some(object)) if object.depth > 0 => {
                    object.depth -= 1;
                    if object.depth == 0 {
                        object.field.clear();
                    }
                }
                (Event::End(_), Some(object)) => {
                    self.learn(object);
                    self.at = after;
                    open = None;
                    if after - start > most {
                        return Some(false);
                    }
                }
                _ => {}
            }
        }
    }

    fn order(&self) -> Vec<(String, Option<String>)> {
        let mut below: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (id, page) in &self.pages {
            let parent = Some(page.parent.as_str()).filter(|id| self.pages.contains_key(*id));
            below.entry(parent.unwrap_or("")).or_default().push(id);
        }
        for ids in below.values_mut() {
            ids.sort_by_key(|id| {
                (
                    self.pages[*id].position,
                    self.pages[*id].title.to_lowercase(),
                )
            });
        }
        let mut seen = BTreeSet::new();
        let mut order = Vec::new();
        let starts = std::iter::once("").chain(self.pages.keys().map(String::as_str));
        for start in starts {
            let mut open: Vec<(&str, Option<&str>)> = match start {
                "" => Vec::new(),
                id if seen.contains(id) => continue,
                id => vec![(id, None)],
            };
            if start.is_empty() {
                let tops = below.get("").into_iter().flatten().rev();
                open.extend(tops.map(|id| (*id, None)));
            }
            while let Some((id, parent)) = open.pop() {
                if !seen.insert(id) {
                    continue;
                }
                order.push((id.to_owned(), parent.map(str::to_owned)));
                let children = below.get(id).into_iter().flatten().rev();
                open.extend(children.map(|child| (*child, Some(id))));
            }
        }
        order
    }

    pub fn pages(&self) -> Vec<Found> {
        let mut labels: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (page, label) in &self.tags {
            if let Some(name) = self.labels.get(label) {
                labels.entry(page).or_default().push(name);
            }
        }
        let mut files: BTreeMap<&str, Vec<&FileFact>> = BTreeMap::new();
        for file in &self.files {
            files.entry(&file.page).or_default().push(file);
        }
        let ordered = self.order().into_iter();
        ordered
            .map(|(id, parent)| {
                let (at, length) = self.bodies.get(&id).copied().unwrap_or_default();
                Found {
                    title: self.pages[&id].title.clone(),
                    source: format!("{at}:{length}"),
                    more: json!({
                        "labels": labels.get(id.as_str()),
                        "files": files.get(id.as_str()),
                        "old": self.olds.of(&id, &self.bodies),
                        "restricted": self.locks.get(&id),
                        "posted": self.pages[&id].posted,
                    }),
                    place: id,
                    parent,
                }
            })
            .collect()
    }
}

pub fn body_text(raw: &str) -> String {
    let start = "<![CDATA[";
    let inner = raw.strip_prefix(start).unwrap_or(raw);
    let inner = inner.strip_suffix("]]>").unwrap_or(inner);
    inner
        .replace("]]]]><![CDATA[>", "]]>")
        .replace("]] >", "]]>")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPORT: &str = r#"<?xml version="1.0"?><hibernate-generic datetime="2026-01-01">
<object class="Page" package="p"><id name="id">2</id><property name="title"><![CDATA[Berth & plan]]></property><property name="position">3</property>
<property name="parent" class="Page" package="p"><id name="id">1</id></property><collection name="historicalVersions"><element class="Page"><id name="id">9</id></element></collection><property name="contentStatus"><![CDATA[current]]></property></object>
<object class="Page" package="p"><id name="id">1</id><property name="title">Harbour &amp; home</property><property name="contentStatus"><![CDATA[current]]></property></object>
<object class="Page" package="p"><id name="id">9</id><property name="title">Old</property><property name="originalVersion" class="Page"><id name="id">2</id></property></object>
<object class="Page" package="p"><id name="id">8</id><property name="title">Gone</property><property name="contentStatus"><![CDATA[deleted]]></property></object>
<object class="BodyContent" package="p"><id name="id">5</id><property name="body"><![CDATA[<p>Ünder</p><x><![CDATA[code]] ></x>]]></property><property name="content" class="Page" package="p"><id name="id">2</id></property></object>
<object class="Attachment" package="p"><id name="id">7</id><property name="title"><![CDATA[pier.png]]></property><property name="contentType"><![CDATA[image/png]]></property><property name="version">2</property><property name="containerContent" class="Page"><id name="id">2</id></property></object>
<object class="Label" package="p"><id name="id">4</id><property name="name"><![CDATA[safety]]></property><property name="namespace"><![CDATA[global]]></property></object>
<object class="Labelling" package="p"><id name="id">6</id><property name="label" class="Label"><id name="id">4</id></property><property name="content" class="Page"><id name="id">2</id></property></object>
</hibernate-generic>"#;

    #[test]
    fn an_export_is_read_in_steps_and_put_in_order() {
        let mut facts = Facts::default();
        let mut steps = 0;
        while !facts
            .scan(
                &EXPORT.as_bytes()[usize::try_from(facts.at).unwrap_or(0)..],
                1,
            )
            .expect("readable")
        {
            steps += 1;
        }
        assert_eq!(steps, 8);
        let pages = facts.pages();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].title, "Harbour & home");
        assert_eq!(
            (pages[1].title.as_str(), pages[1].parent.as_deref()),
            ("Berth & plan", Some("1"))
        );
        assert_eq!(pages[1].more["labels"], json!(["safety"]));
        assert_eq!(pages[1].more["files"][0]["path"], "attachments/2/7/2");
        let (at, length) = pages[1].source.split_once(':').expect("a range");
        let at: usize = at.parse().expect("a number");
        let length: usize = length.parse().expect("a number");
        let text = body_text(&EXPORT[at..at + length]);
        assert_eq!(text, "<p>Ünder</p><x><![CDATA[code]]></x>");
        assert_eq!(
            Facts::default().scan(&b"<a><object class=\"Page\">"[..], 1),
            None
        );
    }
}
