use crate::desk::Desk;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

pub struct Sent {
    pub stamp: u64,
    pub kept: usize,
    pub bytes: Vec<u8>,
}

const MOST_SENT: usize = 100;

struct Seal {
    stamp: u64,
    is_grown: bool,
    from: usize,
    length: usize,
    print: u64,
}

#[derive(Default)]
pub(crate) struct Shelf {
    known: HashSet<String>,
    is_other: bool,
    is_cleared: bool,
    sent: Vec<Seal>,
}

fn print(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

fn is_empty(order: &Value, key: &str) -> bool {
    order[key]
        .as_str()
        .is_some_and(|text| text.trim().is_empty())
}

impl Shelf {
    pub(crate) fn begun(&mut self, view: &Value) {
        let comments = view["comments"].as_array().into_iter().flatten();
        self.known = comments
            .filter_map(|comment| comment["name"].as_str().map(Into::into))
            .collect();
    }

    fn was_there(&self, comment: Option<&Value>) -> bool {
        let name = comment.and_then(|comment| comment["name"].as_str());
        name.is_none_or(|name| self.known.contains(name))
    }

    pub(crate) fn removes(&self, order: &Value, aim: Option<&Value>) -> bool {
        let told = |key: &str| order[key].as_str().unwrap_or_default();
        match (told("on"), told("do")) {
            ("comment", "remove" | "erase") => self.was_there(aim),
            ("file", "detach" | "removeBookmark") => true,
            ("file", "about") => is_empty(order, "value"),
            ("content", "removeAdded" | "removeLink") => true,
            ("content", "text") => is_empty(order, "text"),
            ("content", "picture") => {
                matches!(order["change"]["do"].as_str(), Some("remove" | "swap"))
            }
            ("mark", "clear") => true,
            ("sheet", "remove" | "swap") => true,
            _ => false,
        }
    }
}

impl Desk {
    pub(crate) fn cleared(&mut self, answer: &mut Value, is_pages: bool) -> Result<(), String> {
        self.shelf.is_cleared |= !is_pages;
        let is_signed = self.document()?.is_signed();
        if let Some(notices) = answer["notices"].as_array_mut().filter(|_| is_signed) {
            notices.push(json!({ "kind": "stays" }));
        }
        Ok(())
    }

    fn bytes_now(&self) -> Result<Arc<Vec<u8>>, String> {
        let is_new = self.shelf.is_cleared && !self.document()?.is_signed();
        match is_new {
            true => self.session.save_full_bytes(self.doc),
            false => self.session.save_bytes(self.doc),
        }
        .map_err(|error| crate::answers::trouble(&error))
    }

    pub fn save(&self) -> Result<Vec<u8>, String> {
        self.bytes_now().map(Arc::unwrap_or_clone)
    }

    pub fn send(&mut self, is_whole: bool) -> Result<Sent, String> {
        let stamp = self.stamp()?;
        let base = self.base_now()?;
        let bytes = self.bytes_now()?;
        let start = self.document()?.file_bytes();
        let is_grown = bytes.starts_with(&start);
        let kept = match is_grown && !is_whole && !self.shelf.is_other {
            true => start.len().min(bytes.len() - 1),
            false => 0,
        };
        self.steps.sent(stamp, base);
        if self.shelf.sent.len() == MOST_SENT {
            self.shelf.sent.remove(0);
        }
        self.shelf.sent.push(Seal {
            stamp,
            is_grown,
            from: kept,
            length: bytes.len(),
            print: print(&bytes[kept..]),
        });
        let bytes = match kept {
            0 => Arc::unwrap_or_clone(bytes),
            _ => bytes[kept..].to_vec(),
        };
        Ok(Sent { stamp, kept, bytes })
    }

    pub(crate) fn sent_as(&self, bytes: &[u8]) -> Option<u64> {
        let is_it =
            |seal: &&Seal| bytes.len() == seal.length && print(&bytes[seal.from..]) == seal.print;
        self.shelf.sent.iter().find(is_it).map(|seal| seal.stamp)
    }

    pub fn kept(&mut self, stamp: u64) {
        self.saved = stamp;
        self.steps.kept(stamp);
        let sent = std::mem::take(&mut self.shelf.sent);
        if let Some(seal) = sent.iter().rfind(|seal| seal.stamp == stamp) {
            self.shelf.is_other = !seal.is_grown;
        }
    }
}
