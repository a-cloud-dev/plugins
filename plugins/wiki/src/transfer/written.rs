use std::collections::BTreeMap;

use acloud::serde_json::{Value, json};

use super::paths::encoded;
use crate::document::{UPLOAD, page_id_of};
use crate::markup::escape;
use crate::shortcuts::PlacedLink;
use crate::tables::WikiPage;
use crate::{html, markdown};

pub fn end_of(form: &str) -> &'static str {
    if form == "html" { "html" } else { "md" }
}

pub fn beside(from: &str, to: &str) -> String {
    let up = from.matches('/').count();
    let start = if up == 0 {
        "./".to_owned()
    } else {
        "../".repeat(up)
    };
    start + &encoded(to)
}

pub struct Writer<'a> {
    pub form: &'a str,
    pub place: &'a str,
    pub pages: BTreeMap<i64, String>,
    pub files: BTreeMap<String, String>,
    pub shortcut: Option<i32>,
    pub links: Vec<PlacedLink>,
    pub restricted: Vec<String>,
}

impl Writer<'_> {
    pub fn relink(&self, node: &mut Value) {
        if node["type"] == "image" {
            let source = node["attrs"]["src"].as_str().unwrap_or_default();
            let path = source
                .strip_prefix(UPLOAD)
                .and_then(|blob| self.files.get(blob));
            if let Some(path) = path {
                node["attrs"]["src"] = json!(beside(self.place, path));
            }
        }
        let marks = node.get_mut("marks").and_then(Value::as_array_mut);
        for mark in marks.into_iter().flatten() {
            let page = mark["attrs"]["href"].as_str().and_then(page_id_of);
            if let Some(place) = page.and_then(|page| self.pages.get(&page)) {
                let path = format!("{place}.{}", end_of(self.form));
                mark["attrs"]["href"] = json!(beside(self.place, &path));
            }
        }
        if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
            children.iter_mut().for_each(|child| self.relink(child));
        }
    }

    fn markdown(
        &self,
        page: &WikiPage,
        doc: &Value,
        labels: &[String],
        files: &[String],
    ) -> String {
        let mut head = String::new();
        let emoji = json!(page.emoji);
        for (name, value, is_empty) in [
            ("posted", json!(page.posted_at), page.posted_at.is_none()),
            ("emoji", emoji, page.emoji.is_empty()),
            ("shortcut", json!(self.shortcut), self.shortcut.is_none()),
            ("links", json!(self.links), self.links.is_empty()),
            (
                "restricted",
                json!(self.restricted),
                self.restricted.is_empty(),
            ),
            ("labels", json!(labels), labels.is_empty()),
            ("files", json!(files), files.is_empty()),
        ] {
            if !is_empty {
                head.push_str(&format!("{name}: {value}\n"));
            }
        }
        if !head.is_empty() {
            head = format!("---\n{head}---\n\n");
        }
        format!("{head}# {}\n\n{}", page.title, markdown::write(doc))
    }

    pub fn write(&self, page: &WikiPage, doc: &Value, labels: &[String], language: &str) -> String {
        let files = self.files.values();
        let files: Vec<String> = files.map(|path| beside(self.place, path)).collect();
        if self.form == "markdown" {
            return self.markdown(page, doc, labels, &files);
        }
        let named = self.files.values().zip(&files);
        let listed: String = named
            .map(|(path, address)| {
                let name = path.rsplit('/').next().unwrap_or_default();
                format!("<li><a href=\"{address}\">{}</a></li>", escape(name))
            })
            .collect();
        let footer = if listed.is_empty() {
            String::new()
        } else {
            format!("<footer><ul>{listed}</ul></footer>")
        };
        let posted = page.posted_at.map_or(String::new(), |at| {
            let at = json!(at);
            format!(" data-posted=\"{}\"", at.as_str().unwrap_or_default())
        });
        let shortcut = self
            .shortcut
            .map_or(String::new(), |at| format!(" data-shortcut=\"{at}\""));
        let links = if self.links.is_empty() {
            String::new()
        } else {
            format!(" data-links=\"{}\"", escape(&json!(self.links).to_string()))
        };
        let restricted = if self.restricted.is_empty() {
            String::new()
        } else {
            format!(" data-restricted=\"{}\"", self.restricted.join(","))
        };
        let body = format!(
            "<nav><a href=\"{}\">⌂</a></nav><h1>{} {}</h1><main data-emoji=\"{}\" data-labels=\"{}\"{posted}{shortcut}{links}{restricted}>{}</main>{footer}",
            beside(self.place, "index.html"),
            escape(&page.emoji),
            escape(&page.title),
            escape(&page.emoji),
            escape(&labels.join(",")),
            html::write(doc),
        );
        html::page(&page.title, language, &body)
    }
}
