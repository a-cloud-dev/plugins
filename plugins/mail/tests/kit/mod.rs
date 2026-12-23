#![allow(dead_code)]

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use mail as _;

pub struct Post {
    pub app: TestApp,
}

pub fn text(words: &str) -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": words}]}]})
}

pub fn letter(key: &str, to: &str, subject: &str, words: &str) -> Value {
    json!({
        "key": key, "from": "1@example.org", "to": [{"address": to}],
        "subject": subject, "body": text(words),
    })
}

impl Post {
    pub fn start() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        app.stand_ins().add_person("1", "Ada Berg");
        app.stand_ins().add_person("2", "Ben Cole");
        app.sign_in("1", "Ada Berg");
        Self { app }
    }

    pub fn ada(&mut self) -> &mut Self {
        self.app.sign_in("1", "Ada Berg");
        self
    }

    pub fn ben(&mut self) -> &mut Self {
        self.app.sign_in("2", "Ben Cole");
        self
    }

    pub fn arrive(&mut self, from: &str, subject: &str, words: &str) -> String {
        let mut held = self.app.stand_ins();
        held.mail.receive("1", from, subject, words)
    }

    pub fn send(&mut self, method: Method, path: &str, input: &Value) -> Answer {
        self.app.visit(method, path, input)
    }

    pub fn post(&mut self, path: &str, input: Value) -> Answer {
        self.send(Method::Post, path, &input)
    }

    pub fn put(&mut self, path: &str, input: Value) -> Answer {
        self.send(Method::Put, path, &input)
    }

    pub fn delete(&mut self, path: &str) -> Answer {
        self.send(Method::Delete, path, &json!({}))
    }

    pub fn get(&mut self, path: &str) -> Answer {
        self.send(Method::Get, path, &json!({}))
    }

    #[track_caller]
    pub fn page(&mut self, path: &str) -> Value {
        match self.get(path) {
            Answer::Page(screen) => from_str(&screen.props).expect("properties are JSON"),
            other => panic!("{path} showed {other:?}"),
        }
    }

    #[track_caller]
    pub fn told(answer: Answer) -> Value {
        match answer {
            Answer::Data(value) => from_str(&value).expect("data is JSON"),
            other => panic!("answered {other:?}"),
        }
    }

    #[track_caller]
    pub fn ask(&mut self, path: &str, input: Value) -> Value {
        Self::told(self.post(path, input))
    }

    #[track_caller]
    pub fn deed(&mut self, act: &str, talks: &[&str], place: &str, value: &str) -> Value {
        let deed = json!({"act": act, "talks": talks, "place": place, "value": value});
        self.ask("/do", deed)
    }

    #[track_caller]
    pub fn subjects(&mut self, path: &str) -> Vec<String> {
        let page = self.page(path);
        let rows = page["list"]["rows"].as_array().expect("rows").clone();
        rows.iter()
            .map(|row| row["subject"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    #[track_caller]
    pub fn row(&mut self, path: &str, subject: &str) -> Value {
        let page = self.page(path);
        let rows = page["list"]["rows"].as_array().expect("rows").clone();
        let mut rows = rows.into_iter();
        rows.find(|row| row["subject"] == subject)
            .unwrap_or_else(|| panic!("no row {subject} at {path}"))
    }

    pub fn learn(&mut self) {
        while self.ask("/index", json!({}))["complete"] != true {}
    }
}

#[track_caller]
pub fn refused(answer: Answer) -> String {
    match answer {
        Answer::Invalid(found) => found[0].1.clone(),
        other => panic!("not refused: {other:?}"),
    }
}
