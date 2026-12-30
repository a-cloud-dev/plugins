use std::fmt::Write;

use acloud::fetch::Body;
use acloud::host::SettingValue;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_slice, json};
use sha1::{Digest, Sha1};

use super::{Desk, zipped};

pub const API: &str = "https://api.github.com/repos/harbour/thesis";
pub const PAGE: &str = "https://github.com/harbour/thesis";
pub const FIRST: &str = "1111111111111111111111111111111111111111";
pub const SECOND: &str = "2222222222222222222222222222222222222222";
pub const THIRD: &str = "3333333333333333333333333333333333333333";
pub const MAIN: &str =
    "\\documentclass{article}\n\\begin{document}\none\ntwo\nthree\nfour\n\\end{document}\n";

pub struct Code {
    pub desk: Desk,
    pub project: i64,
    tree: Vec<Value>,
}

pub fn on() -> Desk {
    let mut desk = Desk::undeclared();
    desk.app
        .set_setting("code_hosts", SettingValue::Boolean(true));
    desk
}

pub fn mark(bytes: &[u8]) -> String {
    let mut hash = Sha1::new();
    hash.update(format!("blob {}\0", bytes.len()));
    hash.update(bytes);
    hash.finalize().iter().fold(String::new(), |mut mark, one| {
        let _ = write!(mark, "{one:02x}");
        mark
    })
}

pub fn blob(path: &str, bytes: &[u8]) -> Value {
    json!({"path": path, "type": "blob", "mode": "100644", "sha": mark(bytes)})
}

pub fn packed(files: &[(&str, &[u8])]) -> Vec<u8> {
    let named = files
        .iter()
        .map(|(path, bytes)| (format!("harbour-thesis-1/{path}"), *bytes));
    let named: Vec<(String, &[u8])> = named.collect();
    let named: Vec<(&str, &[u8])> = named
        .iter()
        .map(|(path, bytes)| (path.as_str(), *bytes))
        .collect();
    zipped(&named)
}

pub fn far(desk: &mut Desk, head: &str, files: &[(&str, &[u8])]) -> Vec<Value> {
    let tree: Vec<Value> = files
        .iter()
        .map(|(path, bytes)| blob(path, bytes))
        .collect();
    let mut held = desk.app.stand_ins();
    held.answer(API, 200, r#"{"default_branch":"main"}"#);
    let at = json!({"object": {"sha": head}}).to_string();
    held.answer(&format!("{API}/git/ref/heads/main"), 200, at);
    held.answer(&format!("{API}/zipball/"), 200, packed(files));
    for (_, bytes) in files {
        held.answer(&format!("{API}/git/blobs/{}", mark(bytes)), 200, *bytes);
    }
    drop(held);
    planted(desk, &tree);
    tree
}

fn planted(desk: &mut Desk, tree: &[Value]) {
    let mut held = desk.app.stand_ins();
    held.answer(
        &format!("{API}/git/commits/"),
        200,
        r#"{"tree":{"sha":"t0"}}"#,
    );
    let tree = json!({"sha": "t0", "tree": tree, "truncated": false}).to_string();
    held.answer(&format!("{API}/git/trees/t0"), 200, tree);
}

impl Code {
    pub fn start(files: &[(&str, &[u8])]) -> Self {
        let mut desk = on();
        let tree = far(&mut desk, FIRST, files);
        let answer = desk.post("/projects/code", json!({"page": PAGE, "key": "abc"}));
        let project = Desk::made(&answer);
        Self {
            desk,
            project,
            tree,
        }
    }

    pub fn of(desk: Desk, project: i64) -> Self {
        Self {
            desk,
            project,
            tree: Vec::new(),
        }
    }

    pub fn far(&mut self, head: &str, files: &[(&str, &[u8])]) {
        self.tree = far(&mut self.desk, head, files);
    }

    pub fn also(&mut self, more: &[Value]) {
        self.tree.extend_from_slice(more);
        planted(&mut self.desk, &self.tree);
    }

    pub fn path(&self, rest: &str) -> String {
        format!("/projects/{}/code{rest}", self.project)
    }

    #[track_caller]
    pub fn fetched(&mut self, input: Value) -> Value {
        let path = self.path("/fetch");
        Desk::answered(&self.desk.post(&path, input))
    }

    pub fn send(&mut self, message: &str) -> Answer {
        let shown = self.desk.data(&self.path(""));
        let input = json!({"message": message, "page": shown["page"], "branch": shown["branch"], "files": shown["changed"]});
        self.desk.post(&self.path("/send"), input)
    }

    #[track_caller]
    pub fn text(&mut self, path: &str) -> String {
        let id = self.desk.entry(self.project, path);
        self.desk.state(self.project)["files"][id.to_string()]
            .as_str()
            .expect("a text")
            .to_owned()
    }

    pub fn typed(&mut self, path: &str, text: &str) {
        let id = self.desk.entry(self.project, path);
        self.desk
            .typed(self.project, "1", json!({id.to_string(): text}));
    }

    #[track_caller]
    pub fn put(&mut self, folder: &str, name: &str, bytes: &[u8]) {
        let files = format!("/projects/{}/files", self.project);
        let sent = self
            .desk
            .send(&files, json!({"folder": folder}), name, bytes);
        assert!(matches!(sent, Answer::Data(_)), "{sent:?}");
    }

    #[track_caller]
    pub fn delete(&mut self, path: &str) {
        let entry = self.desk.entry(self.project, path);
        let path = format!("/projects/{}/entries/{entry}", self.project);
        assert_eq!(self.desk.delete(&path), Answer::Done);
    }

    #[track_caller]
    pub fn changed(&mut self) -> Value {
        let path = self.path("");
        self.desk.data(&path)["changed"].clone()
    }

    #[track_caller]
    pub fn kinds(&mut self) -> Vec<(String, String)> {
        let changed = self.changed();
        let word = |one: &Value| one.as_str().expect("a word").to_owned();
        let all = changed.as_array().expect("a list").iter();
        all.map(|one| (word(&one["path"]), word(&one["what"])))
            .collect()
    }

    pub fn sent(&mut self) -> Vec<(Method, String, Value)> {
        let held = self.desk.app.stand_ins();
        let body = |body: &Body| match body {
            Body::Bytes(bytes) => from_slice(bytes).unwrap_or_default(),
            Body::Blob(id) => {
                let stored = held.blob(id).map(|(bytes, _)| bytes);
                from_slice(stored.unwrap_or_default()).unwrap_or_default()
            }
            Body::Empty => Value::Null,
        };
        let told = held.requests.iter();
        let told = told.filter(|one| one.method != Method::Get);
        told.map(|one| (one.method, one.url.clone(), body(&one.body)))
            .collect()
    }

    pub fn takes(&mut self, head: &str) {
        let mut held = self.desk.app.stand_ins();
        held.answer(&format!("{API}/git/blobs"), 201, r#"{"sha":"b1"}"#);
        held.answer(&format!("{API}/git/trees"), 201, r#"{"sha":"t1"}"#);
        let made = json!({"sha": head}).to_string();
        held.answer(&format!("{API}/git/commits"), 201, made);
        held.answer(&format!("{API}/git/refs/heads/main"), 200, "{}");
        drop(held);
        planted(&mut self.desk, &self.tree);
    }

    pub fn tree_sent(&mut self) -> Vec<Value> {
        let sent = self.sent();
        let found = sent.iter().rfind(|one| one.1.ends_with("/git/trees"));
        let files = found.and_then(|one| one.2["tree"].as_array().cloned());
        files.unwrap_or_default()
    }
}
