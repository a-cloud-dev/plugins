use std::cell::RefCell;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use acloud::serde_json::to_string_pretty;
use chat::matrix::wire::Reply;

use crate::city::City;
use crate::dialogue::{Dialogue, Turn, answer_of, ask, folder};
use crate::line::{Heard, heard, respond};

struct Tape {
    city: RefCell<City>,
    turns: Vec<Turn>,
}

fn answered(tape: &Mutex<Tape>, heard: &Heard) -> Reply {
    let begun = Instant::now();
    loop {
        {
            let mut tape = tape.lock().expect("the tape runs");
            let reply = ask(&tape.city, &heard.token, &heard.ask);
            let wait = Duration::from_millis(reply.wait.unwrap_or_default());
            if begun.elapsed() >= wait {
                tape.turns.push(Turn {
                    token: heard.token.clone(),
                    method: heard.ask.method.clone(),
                    path: heard.ask.path.clone(),
                    query: heard.ask.query.clone(),
                    media_type: heard.ask.media_type.clone(),
                    body: String::from_utf8_lossy(&heard.ask.body).into_owned(),
                    status: reply.status,
                    answer: answer_of(&reply),
                });
                return reply;
            }
        }
        sleep(Duration::from_millis(20));
    }
}

#[test]
#[ignore = "records a dialogue with a real program, see tests/matrix/programs"]
fn record() {
    let name = std::env::var("DIALOGUE").expect("DIALOGUE names the file");
    let program = std::env::var("PROGRAM").expect("PROGRAM names the program");
    let listener = TcpListener::bind("127.0.0.1:8448").expect("the port is free");
    let tape = Arc::new(Mutex::new(Tape {
        city: RefCell::new(City::default()),
        turns: Vec::new(),
    }));
    for stream in listener.incoming().flatten() {
        let tape = Arc::clone(&tape);
        let Some(heard) = heard(&stream) else {
            continue;
        };
        if heard.ask.path == "/finished" {
            break;
        }
        spawn(move || respond(stream, &answered(&tape, &heard)));
    }
    let turns = std::mem::take(&mut tape.lock().expect("the tape runs").turns);
    let text = to_string_pretty(&Dialogue { program, turns }).expect("JSON");
    std::fs::write(folder().join(name), text + "\n").expect("the dialogue is written");
}
