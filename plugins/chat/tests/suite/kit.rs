use crate::calendar;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;

pub struct Office {
    pub app: TestApp,
    pub harbour: String,
    keys: u32,
}

impl Office {
    pub fn start() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        let harbour = {
            let mut held = app.stand_ins();
            for person in ["ada", "ben", "cleo"] {
                held.add_person(person, person);
            }
            held.chat.add_room("harbour", &["ada", "ben"])
        };
        app.sign_in("ada", "ada");
        Self {
            app,
            harbour,
            keys: 0,
        }
    }

    pub fn with_calendar() -> Self {
        let mut office = Self::start();
        calendar::stand_in(&mut office.app.stand_ins());
        office
    }

    pub fn be(&mut self, person: &str) -> &mut Self {
        self.app.sign_in(person, person);
        self
    }

    pub fn key(&mut self) -> String {
        self.keys += 1;
        format!("key-{}", self.keys)
    }

    pub fn heard(&mut self, person: &str, text: &str) -> String {
        let room = self.harbour.clone();
        self.app.stand_ins().chat.say(&room, person, text)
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
        self.props(&path)
    }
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
