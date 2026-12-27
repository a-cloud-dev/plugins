mod elements;
mod macros;
#[cfg(test)]
mod tests;
mod tokens;

use std::collections::BTreeSet;

use acloud::serde_json::{Value, from_str, json};

use crate::compose::Composer;
use crate::shortcuts::PlacedLink;
pub use tokens::{Tag, Token, decode, tokens};

pub const PERSON: &str = "@";
pub const PERSON_LINK: &str = "import:person:";
pub const EMBEDDED: &str = "data:";
pub const PAGE: &str = "import:page:";
pub const TITLE: &str = "import:title:";
pub const FILE: &str = "import:file:";

#[derive(Debug, Default)]
pub struct Read {
    pub blocks: Vec<Value>,
    pub left_out: BTreeSet<String>,
    pub files: Vec<(String, String)>,
    pub emoji: String,
    pub labels: Vec<String>,
    pub posted: String,
    pub shortcut: Option<i32>,
    pub links: Vec<PlacedLink>,
    pub restricted: Vec<String>,
}

enum End {
    Nothing,
    Skip,
    Mark,
    Flush,
    List,
    Item,
    Table,
    Row { header: bool },
    Cell { spans: (u64, u64) },
    Lines,
    Heading(u8),
    Panel(&'static str),
    Expand,
    ExpandTitle,
    Code(String),
    Status(&'static str),
    Macro,
    Parameter(String),
    TaskState,
    Link,
    Picture,
    Body,
}

#[derive(Default)]
struct Macro {
    name: String,
    title: String,
    language: String,
    colour: String,
    label: String,
    code: String,
}

#[derive(Default)]
struct Link {
    target: Option<Value>,
    label: String,
    width: Option<u32>,
    is_marked: bool,
}

struct Page {
    to: Composer,
    stack: Vec<(String, End)>,
    skips: usize,
    tables: usize,
    header_cells: bool,
    kept_space: usize,
    capture: Vec<String>,
    macros: Vec<Macro>,
    links: Vec<Link>,
    expands: Vec<String>,
    body: Option<&'static str>,
    left_out: BTreeSet<String>,
    files: Vec<(String, String)>,
    names_file: bool,
    emoji: String,
    labels: Vec<String>,
    posted: String,
    shortcut: Option<i32>,
    placed: Vec<PlacedLink>,
    restricted: Vec<String>,
    is_ours: bool,
}

fn body_of(text: &str) -> Option<&'static str> {
    ["id=\"main-content\"", "<main", "<body"]
        .into_iter()
        .find(|start| text.contains(start))
}

fn is_file(address: &str) -> bool {
    let path = address.split(['?', '#']).next().unwrap_or_default();
    let name = path.rsplit('/').next().unwrap_or_default();
    let end = name.rsplit_once('.').map(|(_, end)| end.to_lowercase());
    let is_page = matches!(end.as_deref(), None | Some("html" | "htm" | "action"));
    !is_page && !address.contains(':')
}

fn is_body(tag: &Tag, mark: &str) -> bool {
    match mark {
        "<main" => tag.name == "main",
        "<body" => tag.name == "body",
        _ => tag.get("id") == "main-content",
    }
}

pub fn read(text: &str) -> Read {
    let mut page = Page {
        to: Composer::new(),
        stack: Vec::new(),
        skips: 0,
        tables: 0,
        header_cells: false,
        kept_space: 0,
        capture: Vec::new(),
        macros: Vec::new(),
        links: Vec::new(),
        expands: Vec::new(),
        body: body_of(text),
        left_out: BTreeSet::new(),
        files: Vec::new(),
        names_file: false,
        emoji: String::new(),
        labels: Vec::new(),
        posted: String::new(),
        shortcut: None,
        placed: Vec::new(),
        restricted: Vec::new(),
        is_ours: false,
    };
    for token in tokens(text) {
        page.take(token);
    }
    while let Some((_, end)) = page.stack.pop() {
        page.end(end);
    }
    Read {
        blocks: page.to.finish(),
        left_out: page.left_out,
        files: page.files,
        emoji: page.emoji,
        labels: page.labels,
        posted: page.posted,
        shortcut: page.shortcut,
        links: page.placed,
        restricted: page.restricted,
    }
}

impl Page {
    fn look_for_files(&mut self, token: &Token) {
        match token {
            Token::Open(tag) if tag.name == "a" => {
                let address = tag.get("href");
                self.names_file = is_file(address);
                if self.names_file {
                    self.files.push((address.to_owned(), String::new()));
                }
            }
            Token::Text(text) if self.names_file => {
                if let Some((_, name)) = self.files.last_mut() {
                    name.push_str(text.trim());
                }
            }
            Token::Close(name) if name == "a" => self.names_file = false,
            _ => {}
        }
    }

    fn take(&mut self, token: Token) {
        self.look_for_files(&token);
        match token {
            Token::Open(tag) if self.body.is_some() => {
                if self.body.is_some_and(|mark| is_body(&tag, mark)) {
                    self.body = None;
                    self.is_ours = tag.attrs.iter().any(|(name, _)| name == "data-emoji");
                    tag.get("data-emoji").clone_into(&mut self.emoji);
                    let labels = tag.get("data-labels").split(',');
                    self.labels = labels.map(str::to_owned).collect();
                    tag.get("data-posted").clone_into(&mut self.posted);
                    self.shortcut = tag.get("data-shortcut").parse().ok();
                    let placed = from_str(tag.get("data-links"));
                    self.placed = placed.unwrap_or_default();
                    let locks = tag.get("data-restricted").split(',');
                    let locks = locks.filter(|kind| !kind.is_empty());
                    self.restricted = locks.map(str::to_owned).collect();
                    self.stack.push((tag.name, End::Body));
                }
            }
            _ if self.body.is_some() => {}
            Token::Open(tag) => {
                let closed = tag.closed;
                let name = tag.name.clone();
                let end = if self.skips > 0 {
                    End::Nothing
                } else {
                    self.start(&tag)
                };
                if closed {
                    self.end(end);
                } else {
                    self.stack.push((name, end));
                }
            }
            Token::Close(name) => self.close(&name),
            Token::Text(text) => self.text(&text),
            Token::Raw(text) => self.raw(text),
        }
    }

    fn close(&mut self, name: &str) {
        let Some(at) = self.stack.iter().rposition(|(held, _)| held == name) else {
            return;
        };
        while self.stack.len() > at {
            if let Some((_, end)) = self.stack.pop() {
                self.end(end);
            }
        }
    }

    fn raw(&mut self, text: &str) {
        if self.skips > 0 {
            return;
        }
        match self.capture.last_mut() {
            Some(held) => held.push_str(text),
            None => self.to.text(text),
        }
    }

    fn text(&mut self, text: &str) {
        if self.skips > 0 {
            return;
        }
        if let Some(held) = self.capture.last_mut() {
            held.push_str(text);
            return;
        }
        if self.kept_space > 0 {
            self.to.text(text);
            return;
        }
        let mut words = String::with_capacity(text.len());
        let mut ends_with_space = self.to.ends_with_space();
        for c in text.chars() {
            let is_space = c.is_whitespace() && c != '\u{a0}';
            if !is_space {
                words.push(c);
            } else if !ends_with_space {
                words.push(' ');
            }
            ends_with_space = is_space;
        }
        self.to.text(&words);
    }

    fn capture(&mut self) {
        self.capture.push(String::new());
    }

    fn captured(&mut self) -> String {
        let text = self.capture.pop().unwrap_or_default();
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn picture(&mut self, source: &str, name: &str, width: Option<u32>) {
        let mut attrs = json!({"src": source, "alt": name});
        if let Some(width) = width {
            attrs["width"] = json!(width);
        }
        self.to.inline(json!({"type": "image", "attrs": attrs}));
    }

    fn picture_link(&mut self, address: &str, name: &str) {
        let label = if name.is_empty() { address } else { name };
        self.to
            .mark(json!({"type": "link", "attrs": {"href": address}}));
        self.to.text(label);
        self.to.unmark();
    }
}
