use std::cell::RefCell;
use std::path::PathBuf;

use acloud::prelude::*;
use acloud::serde_json::{Value, from_slice, from_str};
use chat::matrix::answer;
use chat::matrix::wire::{Ask, Carried, Reply};

use crate::city::City;
use crate::desk::Desk;

#[data]
#[derive(Clone)]
pub struct Turn {
    pub token: String,
    pub method: String,
    pub path: String,
    pub query: String,
    pub media_type: String,
    pub body: String,
    pub status: u16,
    pub answer: Value,
}

#[data]
pub struct Dialogue {
    pub program: String,
    pub turns: Vec<Turn>,
}

pub fn answer_of(reply: &Reply) -> Value {
    let Carried::Bytes(bytes) = &reply.body else {
        return Value::Null;
    };
    from_slice(bytes).unwrap_or_else(|_| Value::String(String::from_utf8_lossy(bytes).into_owned()))
}

pub fn ask(city: &RefCell<City>, token: &str, ask: &Ask) -> Reply {
    let desk = Desk {
        city,
        token: token.to_owned(),
    };
    answer(&desk, ask)
}

pub fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/matrix/dialogues")
}

fn replayed(name: &str) -> Dialogue {
    let text = std::fs::read_to_string(folder().join(name)).expect("the dialogue is kept");
    let dialogue: Dialogue = from_str(&text).expect("the dialogue is JSON");
    let city = RefCell::new(City::default());
    for (number, turn) in dialogue.turns.iter().enumerate() {
        let asked = Ask {
            method: turn.method.clone(),
            path: turn.path.clone(),
            query: turn.query.clone(),
            media_type: turn.media_type.clone(),
            body: turn.body.clone().into_bytes(),
            stored: None,
        };
        let reply = ask(&city, &turn.token, &asked);
        let place = format!("{name}, turn {number}: {} {}", turn.method, turn.path);
        assert_eq!(reply.status, turn.status, "{place}");
        assert_eq!(answer_of(&reply), turn.answer, "{place}");
    }
    dialogue
}

#[test]
fn a_program_in_python_is_answered_as_recorded() {
    let dialogue = replayed("nio.json");
    assert_eq!(dialogue.program, "matrix-nio 0.25.2");
    assert!(dialogue.turns.len() > 25);
}

#[test]
fn a_program_of_the_web_is_answered_as_recorded() {
    let dialogue = replayed("js-sdk.json");
    assert_eq!(dialogue.program, "matrix-js-sdk 45.4.0");
    assert!(dialogue.turns.len() > 25);
}
