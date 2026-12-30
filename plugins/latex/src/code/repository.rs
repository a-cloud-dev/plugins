use acloud::blobs::Blob;
use acloud::http::Method;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::hosts::{Host, Kind, absent, branch_name, branch_path};
use super::packing::{Fields, Part};
use super::tree::Tree;
use crate::language::refuse;
use crate::marks;

pub enum Sent {
    Text(String),
    File(Blob),
    Gone,
}

pub struct Change {
    pub path: String,
    pub before: Option<String>,
    pub sent: Sent,
    pub made: Option<String>,
}

const MOST_MARKED: u64 = 1024 * 1024;

impl Change {
    pub fn is(&self, mark: &str) -> Result<bool> {
        let size = match &self.sent {
            Sent::Text(text) => text.len() as u64,
            Sent::File(blob) => blob.size,
            Sent::Gone => 0,
        };
        Ok(size <= MOST_MARKED && self.marked()? == mark)
    }

    pub fn marked(&self) -> Result<String> {
        match (&self.made, &self.sent) {
            (Some(made), _) => Ok(made.clone()),
            (None, Sent::Text(text)) => Ok(marks::of(text.as_bytes())),
            (None, Sent::File(blob)) => marks::of_blob(blob),
            (None, Sent::Gone) => Ok(String::new()),
        }
    }
}

fn text(value: &Value, at: &str) -> String {
    let found = value.pointer(at).and_then(Value::as_str);
    found.unwrap_or_default().to_owned()
}

impl Host {
    pub fn default_branch(&self) -> Result<String> {
        let found = self.found("")?.ok_or_else(absent)?;
        Ok(text(&found, "/default_branch"))
    }

    pub fn head(&self, branch: &str) -> Result<String> {
        let (path, at) = match self.kind {
            Kind::Github => (
                format!("/git/ref/heads/{}", branch_path(branch)),
                "/object/sha",
            ),
            Kind::Gitlab => (
                format!("/repository/branches/{}", branch_name(branch)),
                "/commit/id",
            ),
            Kind::Gitea => (format!("/branches/{}", branch_path(branch)), "/commit/id"),
        };
        let found = self.found(&path)?.unwrap_or_default();
        let head = text(&found, at);
        let is_mark = head.len() >= 40 && head.bytes().all(|one| one.is_ascii_hexdigit());
        if is_mark {
            return Ok(head);
        }
        self.found("")?.ok_or_else(absent)?;
        Err(refuse(
            "This branch does not exist there. An empty repository needs a first file, such as a README",
            "Diesen Branch gibt es dort nicht. Ein leeres Repository braucht eine erste Datei, etwa ein README",
        ))
    }

    pub fn files(&self, head: &str) -> Result<Option<Blob>> {
        let path = match self.kind {
            Kind::Github => format!("/zipball/{head}"),
            Kind::Gitlab => format!("/repository/archive.zip?sha={head}"),
            Kind::Gitea => format!("/archive/{head}.zip"),
        };
        self.blob(&path, "*/*")
    }

    pub fn raw(&self, path: &str, mark: &str, head: &str) -> Result<Option<Blob>> {
        let path = match self.kind {
            Kind::Github => format!("/git/blobs/{mark}"),
            Kind::Gitlab => format!("/repository/blobs/{mark}/raw"),
            Kind::Gitea => format!("/raw/{}?ref={head}", branch_path(path)),
        };
        let accept = match self.kind {
            Kind::Github => "application/vnd.github.raw+json",
            _ => "*/*",
        };
        self.blob(&path, accept)
    }

    pub fn commit(
        &self,
        branch: &str,
        (head, tree): (&str, &Tree),
        message: &str,
        changes: &mut [Change],
    ) -> Result<String> {
        let made = match self.kind {
            Kind::Github => self.on_github(branch, (head, tree), message, changes)?,
            Kind::Gitlab => self.on_gitlab(branch, head, message, changes)?,
            Kind::Gitea => self.on_gitea(branch, message, changes)?,
        };
        match made.is_empty() {
            true => self.head(branch),
            false => Ok(made),
        }
    }

    fn on_github(
        &self,
        branch: &str,
        (head, tree): (&str, &Tree),
        message: &str,
        changes: &mut [Change],
    ) -> Result<String> {
        for change in changes.iter_mut() {
            if let Sent::File(blob) = &change.sent {
                let encoding = ("encoding", Part::Word("base64"));
                let body = Fields::from([("content", Part::File(blob)), encoding]);
                let made = self.told(Method::Post, "/git/blobs", &body)?;
                change.made = Some(text(&made, "/sha"));
            }
        }
        let files = changes.iter().map(|change| {
            let what = match &change.sent {
                Sent::Text(text) => ("content", Part::Word(text)),
                Sent::Gone => ("sha", Part::Nothing),
                Sent::File(_) => (
                    "sha",
                    Part::Word(change.made.as_deref().unwrap_or_default()),
                ),
            };
            Fields::from([
                ("path", Part::Word(&change.path)),
                ("mode", Part::Word(tree.mode(&change.path))),
                ("type", Part::Word("blob")),
                what,
            ])
        });
        let body = Fields::from([
            ("base_tree", Part::Word(&tree.root)),
            ("tree", Part::All(files.collect())),
        ]);
        let tree = text(&self.told(Method::Post, "/git/trees", &body)?, "/sha");
        let body = Fields::from([
            ("message", Part::Word(message)),
            ("tree", Part::Word(&tree)),
            ("parents", Part::Words(vec![head])),
        ]);
        let made = text(&self.told(Method::Post, "/git/commits", &body)?, "/sha");
        let path = format!("/git/refs/heads/{}", branch_path(branch));
        let body = Fields::from([("sha", Part::Word(&made)), ("force", Part::Flag(false))]);
        self.told(Method::Patch, &path, &body)?;
        Ok(made)
    }

    fn on_gitlab(
        &self,
        branch: &str,
        head: &str,
        message: &str,
        changes: &[Change],
    ) -> Result<String> {
        let body = Fields::from([
            ("branch", Part::Word(branch)),
            ("commit_message", Part::Word(message)),
            (
                "actions",
                Part::All(changes.iter().map(|one| action(one, head)).collect()),
            ),
        ]);
        let made = self.told(Method::Post, "/repository/commits", &body)?;
        Ok(text(&made, "/id"))
    }

    fn on_gitea(&self, branch: &str, message: &str, changes: &[Change]) -> Result<String> {
        let body = Fields::from([
            ("branch", Part::Word(branch)),
            ("message", Part::Word(message)),
            ("files", Part::All(changes.iter().map(file).collect())),
        ]);
        let made = self.told(Method::Post, "/contents", &body)?;
        Ok(text(&made, "/commit/sha"))
    }
}

fn named(before: &Option<String>) -> &'static str {
    match before {
        Some(_) => "update",
        None => "create",
    }
}

fn action<'a>(change: &'a Change, head: &'a str) -> Fields<'a> {
    let how = match (&change.sent, &change.before) {
        (Sent::Gone, _) => "delete",
        (_, before) => named(before),
    };
    let mut one = Fields::from([
        ("action", Part::Word(how)),
        ("file_path", Part::Word(&change.path)),
    ]);
    if change.before.is_some() {
        one.insert("last_commit_id", Part::Word(head));
    }
    match &change.sent {
        Sent::Text(text) => {
            one.insert("content", Part::Word(text));
        }
        Sent::File(blob) => {
            one.insert("content", Part::File(blob));
            one.insert("encoding", Part::Word("base64"));
        }
        Sent::Gone => {}
    }
    one
}

fn file(change: &Change) -> Fields<'_> {
    let (how, content) = match &change.sent {
        Sent::Gone => ("delete", None),
        Sent::Text(text) => (named(&change.before), Some(Part::Encoded(text))),
        Sent::File(blob) => (named(&change.before), Some(Part::File(blob))),
    };
    let mut one = Fields::from([
        ("operation", Part::Word(how)),
        ("path", Part::Word(&change.path)),
    ]);
    if let Some(before) = &change.before {
        one.insert("sha", Part::Word(before));
    }
    if let Some(content) = content {
        one.insert("content", content);
    }
    one
}
