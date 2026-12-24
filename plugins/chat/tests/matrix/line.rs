use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

use chat::matrix::wire::{Ask, Carried, Reply};

pub struct Heard {
    pub ask: Ask,
    pub token: String,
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

pub fn heard(stream: &TcpStream) -> Option<Heard> {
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

pub fn respond(mut stream: TcpStream, reply: &Reply) {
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
