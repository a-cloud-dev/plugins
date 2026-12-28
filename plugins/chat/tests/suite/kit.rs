use crate::calendar;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;

const HAPPENED: [&str; 7] = [
    "joined", "invited", "left", "removed", "renamed", "topic", "other",
];

pub struct Office {
    pub app: TestApp,
    pub harbour: String,
    who: String,
    keys: u32,
}

impl Office {
    pub fn start() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        for person in ["ada", "ben", "cleo", "dario"] {
            app.stand_ins().add_person(person, person);
        }
        let mut office = Self {
            app,
            harbour: String::new(),
            who: String::new(),
            keys: 0,
        };
        office.harbour = office.room("harbour", &["ada", "ben"]);
        office.be("ada");
        office
    }

    pub fn room(&mut self, name: &str, people: &[&str]) -> String {
        let before = self.who.clone();
        let wanted = json!({"name": name, "topic": "", "people": people[1..], "listed": false, "key": self.key()});
        let way = go(self.be(people[0]).post("/channels", wanted));
        for person in &people[1..] {
            let joined = self.be(person).post(&format!("{way}/join"), json!({}));
            assert_eq!(joined, Answer::Done);
        }
        self.be(&before);
        way.trim_start_matches("/c/").to_owned()
    }

    pub fn with_calendar() -> Self {
        let mut office = Self::start();
        calendar::stand_in(&mut office.app.stand_ins());
        office
    }

    pub fn allow_sealed(&mut self) {
        self.app.set_cloud_address("https://cloud.example.com");
        self.permit_sealed();
    }

    pub fn permit_sealed(&mut self) {
        let on = acloud::host::SettingValue::Boolean(true);
        self.app.set_setting("sealed_chats", on);
    }

    pub fn be(&mut self, person: &str) -> &mut Self {
        self.app.sign_in(person, person);
        person.clone_into(&mut self.who);
        self
    }

    pub fn pass_time(&mut self) {
        for job in &mut self.app.stand_ins().jobs {
            job.run_at = None;
        }
        self.app.run_jobs().expect("jobs run");
    }

    pub fn key(&mut self) -> String {
        self.keys += 1;
        format!("key-{}", self.keys)
    }

    pub fn heard(&mut self, person: &str, text: &str) -> String {
        let room = self.harbour.clone();
        self.heard_in(&room, person, text)
    }

    pub fn heard_in(&mut self, room: &str, person: &str, text: &str) -> String {
        let before = self.who.clone();
        let words = json!({"text": text, "key": self.key()});
        let sent = value(self.be(person).post(&format!("/c/{room}/say"), words));
        self.be(&before);
        sent["event"].as_str().expect("an event").to_owned()
    }

    pub fn post(&mut self, path: &str, input: Value) -> Answer {
        self.app.visit(Method::Post, path, &input)
    }

    pub fn delete(&mut self, path: &str) -> Answer {
        self.app.visit(Method::Delete, path, &json!({}))
    }

    pub fn there(&self, action: &str) -> String {
        format!("/c/{}/{action}", self.harbour)
    }

    pub fn act(&mut self, action: &str, input: Value) -> Answer {
        let path = self.there(action);
        self.post(&path, input)
    }

    #[track_caller]
    pub fn does(&mut self, action: &str, input: Value) {
        let answer = self.act(action, input);
        assert_eq!(answer, Answer::Done, "{action}");
    }

    #[track_caller]
    pub fn say(&mut self, text: &str) -> Value {
        self.say_with(text, json!({}))
    }

    #[track_caller]
    pub fn say_with(&mut self, text: &str, more: Value) -> Value {
        let mut words = json!({"text": text, "key": self.key()});
        for (name, value) in more.as_object().into_iter().flatten() {
            words[name] = value.clone();
        }
        value(self.act("say", words))
    }

    #[track_caller]
    pub fn props(&mut self, path: &str) -> Value {
        match self.app.visit(Method::Get, path, &json!({})) {
            Answer::Page(screen) => from_str(&screen.props).expect("properties are JSON"),
            other => panic!("{path} showed {other:?}"),
        }
    }

    pub fn status(&mut self, path: &str) -> u16 {
        refused(&self.app.visit(Method::Get, path, &json!({})))
    }

    #[track_caller]
    pub fn talk(&mut self) -> Value {
        let path = format!("/c/{}", self.harbour);
        let mut shown = self.props(&path);
        if let Some(messages) = shown["messages"].as_array_mut() {
            messages.retain(|message| !happened(message));
        }
        shown
    }
}

pub fn happened(message: &Value) -> bool {
    let kind = message["kind"].as_str().unwrap_or_default();
    HAPPENED.contains(&kind)
}

#[track_caller]
pub fn value(answer: Answer) -> Value {
    match answer {
        Answer::Data(value) => from_str(&value).expect("data is JSON"),
        other => panic!("no data but {other:?}"),
    }
}

pub fn refused(answer: &Answer) -> u16 {
    match answer {
        Answer::NotFound => 404,
        Answer::Denied => 403,
        Answer::Invalid(_) => 422,
        Answer::Failed => 500,
        _ => 200,
    }
}

pub fn texts(messages: &Value) -> Vec<&str> {
    messages
        .as_array()
        .into_iter()
        .flatten()
        .filter(|message| !happened(message))
        .filter_map(|message| message["text"].as_str())
        .collect()
}

pub fn go(answer: Answer) -> String {
    value(answer)["go"].as_str().expect("a path").to_owned()
}

pub fn room_named(props: &Value, name: &str) -> Value {
    let rooms = props["frame"]["rooms"].as_array().expect("rooms");
    let found = rooms.iter().find(|room| room["name"] == name);
    found.cloned().unwrap_or(Value::Null)
}

pub fn told(office: &mut Office) -> Vec<(Vec<String>, String)> {
    office.pass_time();
    let mut held = office.app.stand_ins();
    let sent = std::mem::take(&mut held.notifications);
    sent.into_iter()
        .map(|(people, note)| (people, note.kind))
        .collect()
}
