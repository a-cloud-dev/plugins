use acloud::blobs::Blob;
use acloud::http::Method;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::hosts::{Host, Kind, absent, branch_name, branch_path};
use super::tree::Tree;
use crate::language::refuse;
use crate::marks;

pub enum Sent {
    Text(String),
    Bytes(Vec<u8>),
    Gone,
}

pub struct Change {
    pub path: String,
    pub before: Option<String>,
    pub sent: Sent,
    pub made: Option<String>,
}

const MOST_MARKED: usize = 1024 * 1024;

impl Change {
    fn bytes(&self) -> &[u8] {
        match &self.sent {
            Sent::Text(text) => text.as_bytes(),
            Sent::Bytes(bytes) => bytes,
            Sent::Gone => &[],
        }
    }

    pub fn is(&self, mark: &str) -> bool {
        self.bytes().len() <= MOST_MARKED && marks::of(self.bytes()) == mark
    }

    pub fn marked(&self) -> String {
        let known = self.made.clone();
        known.unwrap_or_else(|| marks::of(self.bytes()))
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
        let mut files = Vec::new();
        for Change {
            path, sent, made, ..
        } in changes
        {
            let mut one = json!({"path": path, "mode": tree.mode(path), "type": "blob"});
            match sent {
                Sent::Text(text) => one["content"] = json!(text),
                Sent::Gone => one["sha"] = Value::Null,
                Sent::Bytes(bytes) => {
                    let body = json!({"content": STANDARD.encode(bytes), "encoding": "base64"});
                    let mark = text(&self.told(Method::Post, "/git/blobs", &body)?, "/sha");
                    one["sha"] = json!(mark);
                    *made = Some(mark);
                }
            }
            files.push(one);
        }
        let body = json!({"base_tree": tree.root, "tree": files});
        let tree = self.told(Method::Post, "/git/trees", &body)?;
        let body = json!({"message": message, "tree": tree["sha"], "parents": [head]});
        let made = text(&self.told(Method::Post, "/git/commits", &body)?, "/sha");
        let path = format!("/git/refs/heads/{}", branch_path(branch));
        let body = json!({"sha": made, "force": false});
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
        let action = |Change {
                          path, before, sent, ..
                      }: &Change| {
            let how = match (sent, before) {
                (Sent::Gone, _) => "delete",
                (_, Some(_)) => "update",
                (_, None) => "create",
            };
            let mut one = json!({"action": how, "file_path": path});
            if before.is_some() {
                one["last_commit_id"] = json!(head);
            }
            match sent {
                Sent::Text(text) => one["content"] = json!(text),
                Sent::Bytes(bytes) => {
                    one["content"] = json!(STANDARD.encode(bytes));
                    one["encoding"] = json!("base64");
                }
                Sent::Gone => {}
            }
            one
        };
        let actions: Vec<Value> = changes.iter().map(action).collect();
        let body = json!({"branch": branch, "commit_message": message, "actions": actions});
        let made = self.told(Method::Post, "/repository/commits", &body)?;
        Ok(text(&made, "/id"))
    }

    fn on_gitea(&self, branch: &str, message: &str, changes: &[Change]) -> Result<String> {
        let file = |Change {
                        path, before, sent, ..
                    }: &Change| {
            let (how, bytes) = match (sent, before) {
                (Sent::Gone, _) => ("delete", None),
                (Sent::Text(text), before) => (named(before), Some(text.as_bytes())),
                (Sent::Bytes(bytes), before) => (named(before), Some(bytes.as_slice())),
            };
            let mut one = json!({"operation": how, "path": path});
            if let Some(before) = before {
                one["sha"] = json!(before);
            }
            if let Some(bytes) = bytes {
                one["content"] = json!(STANDARD.encode(bytes));
            }
            one
        };
        let files: Vec<Value> = changes.iter().map(file).collect();
        let body = json!({"branch": branch, "message": message, "files": files});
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
