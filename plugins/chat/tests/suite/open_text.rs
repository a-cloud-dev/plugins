use std::collections::BTreeSet;

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{refused, value};
use crate::pier::Pier;
use crate::programs::question;

const WORD: &str = "Zwergmispel";

fn tables() -> BTreeSet<String> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/migrations");
    let mut tables = BTreeSet::new();
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .expect("the migrations")
        .map(|file| file.expect("a file").path())
        .collect();
    files.sort();
    for file in files {
        let steps = std::fs::read_to_string(file).expect("a migration");
        for line in steps.lines() {
            let name = |start| line.strip_prefix(start)?.split('"').nth(1);
            tables.extend(name("CREATE TABLE").map(str::to_owned));
            name("DROP TABLE").map(|name| tables.remove(name));
        }
    }
    assert!(tables.contains("said") && tables.contains("draft"));
    tables
}

struct Closed {
    pier: Pier,
    before: String,
}

impl Closed {
    fn new() -> Self {
        let mut pier = Pier::new();
        let address = format!("/c/{}/say", pier.bare());
        let words = json!({"text": "Before the lock", "key": "before"});
        let said = value(pier.visit(Method::Post, &address, &words));
        let before = said["event"].as_str().expect("an event").to_owned();
        let line = format!("PUT /rooms/{}/state/m.room.encryption", pier.room);
        let how = json!({"algorithm": "m.megolm.v1.aes-sha2"});
        let ada = pier.ada.clone();
        pier.town.does(&ada, &line, &how);
        Self { pier, before }
    }

    fn act(&mut self, action: &str, input: &Value) -> Answer {
        let address = format!("/c/{}/{action}", self.pier.bare());
        self.pier.visit(Method::Post, &address, input)
    }

    fn sends(&mut self, kind: &str, content: &Value) -> u16 {
        let line = format!("PUT /rooms/{}/send/{kind}/{kind}", self.pier.room);
        let ask = question(&line, content);
        self.pier.town.asked(&self.pier.ben, &ask).status
    }

    fn places_with(&mut self, word: &str) -> Vec<String> {
        let tables = tables();
        let found = self.pier.town.app.run(|| {
            let mut found = Vec::new();
            for table in tables {
                let line = format!(
                    r#"SELECT t::text FROM "{table}" t WHERE t::text LIKE '%' || $1 || '%'"#
                );
                let lines = acloud::db::statement(line.leak()).bind(word.to_owned());
                let lines: Vec<(String,)> = lines.rows()?;
                found.extend(lines.into_iter().map(|(line,)| format!("{table}: {line}")));
            }
            Ok::<_, acloud::Error>(found)
        });
        found.expect("the tables are read")
    }
}

#[test]
fn the_page_cannot_bring_open_text_into_an_encrypted_chat() {
    let mut closed = Closed::new();
    assert_eq!(closed.places_with("Before the lock").len(), 1);
    let event = closed.before.clone();
    let ways = [
        ("say", json!({"text": WORD, "key": "a"})),
        ("say", json!({"text": format!("/me {WORD}"), "key": "b"})),
        ("say", json!({"text": format!("/topic {WORD}"), "key": "c"})),
        ("say", json!({"text": WORD, "thread": event, "key": "d"})),
        ("draft", json!({"text": WORD})),
        ("draft", json!({"text": WORD, "thread": event})),
        ("edit", json!({"event": event, "text": WORD, "key": "e"})),
        (
            "poll",
            json!({"question": WORD, "options": [WORD, "No"], "many": false, "named": false, "key": "f"}),
        ),
    ];
    for (action, input) in ways {
        let answer = closed.act(action, &input);
        assert_eq!(refused(&answer), 422, "{action} {input}");
        assert!(!format!("{answer:?}").contains(WORD), "{answer:?}");
    }
    assert_eq!(closed.places_with(WORD), [""; 0]);
}

#[test]
fn a_program_cannot_bring_open_text_into_an_encrypted_chat() {
    let mut closed = Closed::new();
    let before = format!("${}", closed.before);
    let words = json!({"msgtype": "m.text", "body": WORD});
    let changed = json!({
        "msgtype": "m.text", "body": WORD, "m.new_content": words,
        "m.relates_to": {"rel_type": "m.replace", "event_id": before},
    });
    let half = json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": "AwgAEn", "body": WORD});
    let bare = json!({"algorithm": "m.megolm.v1.aes-sha2", "note": WORD});
    for (kind, content) in [
        ("m.room.message", &words),
        ("m.room.message", &changed),
        ("m.room.encrypted", &half),
        ("m.room.encrypted", &bare),
        ("org.example.note", &words),
    ] {
        let status = closed.sends(kind, content);
        assert!((400..500).contains(&status), "{kind} {content}: {status}");
    }
    assert_eq!(closed.places_with(WORD), [""; 0]);
}

#[test]
fn what_is_sealed_is_not_forwarded_as_an_empty_quote() {
    let mut closed = Closed::new();
    let content = json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": "AwgAEn"});
    assert_eq!(closed.sends("m.room.encrypted", &content), 200);
    let address = format!("/c/{}", closed.pier.bare());
    let Answer::Page(screen) = closed.pier.visit(Method::Get, &address, &json!({})) else {
        panic!("no page");
    };
    let props: Value = acloud::serde_json::from_str(&screen.props).expect("properties");
    let messages = props["messages"].as_array().expect("messages");
    let sealed = messages.last().expect("a message")["id"].clone();
    let made = closed.pier.visit(
        Method::Post,
        "/channels",
        &json!({"name": "Open", "topic": "", "people": [], "listed": false, "key": "open"}),
    );
    let open = crate::kit::go(made).trim_start_matches("/c/").to_owned();
    let passed = json!({"events": [sealed], "to": [open], "text": "", "key": "pass"});
    assert_eq!(refused(&closed.act("forward", &passed)), 422);
}
