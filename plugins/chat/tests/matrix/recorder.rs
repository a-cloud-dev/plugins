use std::cell::RefCell;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};

use acloud::serde_json::to_string_pretty;
use chat::matrix::wire::{Ask, Carried, Reply};

use crate::city::City;
use crate::dialogue::{Dialogue, Turn, answer_of, ask, folder};

struct Tape {
    city: RefCell<City>,
    turns: Vec<Turn>,
}

struct Heard {
    ask: Ask,
    token: String,
}

fn decoded(path: &str) -> String {
    let mut out = Vec::new();
    let mut bytes = path.bytes();
    while let Some(byte) = bytes.next() {
        if byte != b'%' {
            out.push(byte);
            continue;
        }
        let pair: String = bytes.by_ref().take(2).map(char::from).collect();
        out.push(u8::from_str_radix(&pair, 16).expect("two digits"));
    }
    String::from_utf8(out).expect("a path in UTF-8")
}

fn heard(stream: &TcpStream) -> Option<Heard> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut first = line.split_whitespace();
    let (method, target) = (first.next()?.to_owned(), first.next()?.to_owned());
    let (path, query) = target.split_once('?').unwrap_or((&target, ""));
    let mut found = Heard {
        ask: Ask {
            method,
            path: decoded(path),
            query: query.to_owned(),
            ..Ask::default()
        },
        token: String::new(),
    };
    let mut length = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let Some((name, value)) = line.trim().split_once(':') else {
            break;
        };
        match (name.to_lowercase().as_str(), value.trim()) {
            ("content-length", value) => length = value.parse().ok()?,
            ("content-type", value) => found.ask.media_type = value.to_owned(),
            ("authorization", value) => {
                value
                    .trim_start_matches("Bearer ")
                    .clone_into(&mut found.token);
            }
            _ => {}
        }
    }
    found.ask.body = vec![0; length];
    reader.read_exact(&mut found.ask.body).ok()?;
    Some(found)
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

fn respond(mut stream: TcpStream, reply: &Reply) {
    let Carried::Bytes(body) = &reply.body else {
        return;
    };
    let head = format!(
        "HTTP/1.1 {} X\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        reply.status,
        reply.media_type,
        body.len()
    );
    let sent = stream.write_all(head.as_bytes());
    sent.and_then(|()| stream.write_all(body))
        .unwrap_or_default();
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
