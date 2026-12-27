use std::collections::BTreeMap;
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::thread::spawn;
use std::time::{Duration, Instant};

use acloud::serde_json::{Value, from_slice, json};
use acloud::testing::TestApp;
use chat::matrix::wire::{Ask, Carried, Reply};
use chat::programs;

use crate::line::{Heard, heard, respond};

const HOME: (&str, &str) = ("cloud.test", "https://cloud.test");
const PEOPLE: [(&str, &str, &str); 3] = [
    ("ada", "1", "Ada Winter"),
    ("ben", "2", "Ben Okafor"),
    ("cleo", "3", "Cleo Marsh"),
];

pub struct Town {
    pub app: TestApp,
    passes: BTreeMap<String, (usize, String)>,
}

pub fn told(reply: &Reply) -> Value {
    match &reply.body {
        Carried::Bytes(bytes) => from_slice(bytes).unwrap_or_default(),
        Carried::Stored(_) => Value::Null,
    }
}

impl Town {
    pub fn new() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        for (_, id, name) in PEOPLE {
            app.stand_ins().add_person(id, name);
        }
        Self {
            app,
            passes: BTreeMap::new(),
        }
    }

    fn sign_in(&mut self, ask: &Ask) -> Reply {
        let body = ask.json().unwrap_or_default();
        let name = body["identifier"]["user"].as_str().unwrap_or_default();
        let bare = name.trim_start_matches('@').split(':').next();
        let at = PEOPLE.iter().position(|(login, ..)| Some(*login) == bare);
        let is_right = body["password"] == "a-word-for-programs";
        let Some(at) = at.filter(|_| is_right) else {
            return Reply::with(403, &json!({"errcode": "M_FORBIDDEN", "error": "No"}));
        };
        let token = format!("token{}", self.passes.len());
        let device = format!("DEVICE{}", self.passes.len());
        self.passes.insert(token.clone(), (at, device.clone()));
        json!({"user_id": format!("@{}:cloud.test", PEOPLE[at].1), "access_token": token, "device_id": device}).into()
    }

    pub fn asked(&mut self, token: &str, ask: &Ask) -> Reply {
        if ask.method == "POST" && ask.path.ends_with("/v3/login") {
            return self.sign_in(ask);
        }
        let Some((at, device)) = self.passes.get(token).cloned() else {
            let refusal = json!({"errcode": "M_UNKNOWN_TOKEN", "error": "Unknown token"});
            return Reply::with(401, &refusal);
        };
        if ask.path.ends_with("/logout") {
            self.passes.remove(token);
            return json!({}).into();
        }
        self.app.sign_in(PEOPLE[at].1, PEOPLE[at].2);
        self.app
            .run(|| programs::answer(ask, &device, HOME))
            .expect("programs always get an answer")
    }

    pub fn pass(&mut self, name: &str) -> String {
        let body = json!({"type": "m.login.password", "identifier": {"user": name}, "password": "a-word-for-programs"});
        let reply = self.asked("", &question("POST /login", &body));
        told(&reply)["access_token"]
            .as_str()
            .expect("a token")
            .to_owned()
    }

    pub fn does(&mut self, token: &str, line: &str, body: &Value) -> Value {
        let reply = self.asked(token, &question(line, body));
        let answer = told(&reply);
        assert_eq!(reply.status, 200, "{line}: {answer}");
        answer
    }
}

pub fn question(line: &str, body: &Value) -> Ask {
    let (method, target) = line.split_once(' ').expect("a method and a path");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    Ask {
        method: method.to_owned(),
        path: ["/_matrix/client/v3", path].concat(),
        query: query.to_owned(),
        media_type: "application/json".to_owned(),
        body: body.to_string().into_bytes(),
        stored: None,
    }
}

struct Guest {
    stream: TcpStream,
    heard: Heard,
    since: Instant,
}

impl Guest {
    fn is_served(&self, town: &mut Town) -> bool {
        let reply = town.asked(&self.heard.token, &self.heard.ask);
        let wait = Duration::from_millis(reply.wait.unwrap_or_default());
        if self.since.elapsed() < wait {
            return false;
        }
        if let Ok(stream) = self.stream.try_clone() {
            respond(stream, &reply);
        }
        true
    }
}

fn receive(door: &Sender<Guest>) {
    let listener = TcpListener::bind("127.0.0.1:8448").expect("the port is free");
    for stream in listener.incoming().flatten() {
        let door = door.clone();
        spawn(move || {
            if let Some(heard) = heard(&stream) {
                let since = Instant::now();
                drop(door.send(Guest {
                    stream,
                    heard,
                    since,
                }));
            }
        });
    }
}

#[test]
#[ignore = "serves real programs, see tests/matrix/programs"]
fn serve() {
    let (door, guests) = channel();
    spawn(move || receive(&door));
    let mut town = Town::new();
    let mut waiting: Vec<Guest> = Vec::new();
    loop {
        if let Ok(guest) = guests.recv_timeout(Duration::from_millis(50)) {
            if guest.heard.ask.path == "/finished" {
                break;
            }
            waiting.push(guest);
        }
        waiting.retain(|guest| !guest.is_served(&mut town));
    }
}
