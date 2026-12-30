use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
mod core;
pub mod mail;

pub use core::{local, stamp};
pub use mail::{person, with_guests};

use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use calendar as _;

pub const ANNA: (&str, &str) = ("anna", "Anna Berg");
pub const BEN: (&str, &str) = ("ben", "Ben Holt");
pub const MIA: (&str, &str) = ("mia", "Mia Lund");

pub struct World {
    pub app: TestApp,
    pub read_mails: usize,
}

pub fn fields(title: &str, start: &str) -> Value {
    json!({
        "title": title, "description": "", "location": "", "start": start,
        "timeZone": "Europe/Berlin", "duration": "PT1H", "showWithoutTime": false,
        "status": "confirmed", "freeBusyStatus": "busy", "privacy": "public",
        "color": null, "participants": {}, "links": {}, "alerts": [],
        "kind": "event", "bufferBefore": 0, "bufferAfter": 0
    })
}

pub fn daily(times: u32) -> Value {
    json!([{"frequency": "daily", "count": times}])
}

impl World {
    pub fn new() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("test database");
        for (id, name) in [ANNA, BEN, MIA] {
            app.stand_ins().add_person(id, name);
        }
        app.sign_in(ANNA.0, ANNA.1);
        Self { app, read_mails: 0 }
    }

    pub fn gone(&mut self, person: &str, given_to: GivenTo) {
        self.app.stand_ins().remove_person(person, given_to);
        self.app.deliver(PERSON_REMOVED, person).unwrap();
    }

    pub fn act(&mut self, who: (&str, &str)) {
        self.app.sign_in(who.0, who.1);
    }

    pub fn visit(&mut self, method: Method, address: &str, input: &Value) -> Answer {
        self.app.visit(method, address, input)
    }

    pub fn call(&mut self, method: Method, address: &str, input: &Value) -> Value {
        match self.visit(method, address, input) {
            Answer::Data(text) => from_str(&text).unwrap(),
            Answer::Done => Value::Null,
            other => panic!("{address}: {other:?} {:?}", self.app.log()),
        }
    }

    pub fn read(&mut self, address: &str) -> Value {
        self.call(Method::Get, address, &json!({}))
    }

    pub fn page(&mut self, address: &str) -> Value {
        match self.visit(Method::Get, address, &json!({})) {
            Answer::Page(screen) => from_str(&screen.props).unwrap(),
            other => panic!("not a page: {other:?} {:?}", self.app.log()),
        }
    }

    pub fn refused(&mut self, method: Method, address: &str, input: &Value) -> bool {
        let answer = self.visit(method, address, input);
        matches!(
            answer,
            Answer::NotFound | Answer::Denied | Answer::Invalid(_)
        )
    }

    pub fn share(&mut self, calendar: &str, role: &str) -> Value {
        self.share_with(BEN.0, calendar, role)
    }

    pub fn share_with(&mut self, person: &str, calendar: &str, role: &str) -> Value {
        let wanted = json!({"id": person, "kind": "user", "role": role});
        let address = format!("/calendars/{calendar}/shares");
        self.call(Method::Put, &address, &wanted)
    }

    pub fn own(&mut self) -> String {
        let all = self.read("/calendars");
        let own = all
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["isDefault"] == true);
        own.unwrap()["id"].as_str().unwrap().to_owned()
    }

    pub fn create(&mut self, calendar: &str, fields: Value, rules: Value) -> Value {
        let input = json!({"calendarId": calendar, "fields": fields, "recurrenceRules": rules});
        let made = self.call(Method::Post, "/events", &input);
        made["changes"][0]["after"].clone()
    }

    pub fn change(&mut self, event: &Value, scope: &str, at: Option<&str>, patch: Value) -> Value {
        let input = json!({
            "calendarId": event["calendarId"], "uid": event["uid"], "scope": scope,
            "recurrenceId": at, "patch": patch, "recurrenceRules": null, "moveTo": null,
            "expectedSequence": event["sequence"]
        });
        self.call(Method::Put, "/events", &input)
    }

    pub fn repeat(&mut self, event: &Value, scope: &str, at: &str, edit: (Value, Value)) -> Value {
        let input = json!({
            "calendarId": event["calendarId"], "uid": event["uid"], "scope": scope,
            "recurrenceId": at, "patch": edit.0, "recurrenceRules": edit.1, "moveTo": null,
            "expectedSequence": event["sequence"]
        });
        self.call(Method::Put, "/events", &input)
    }

    pub fn undo(&mut self, change: &Value) -> Answer {
        let input = json!({"changeId": change["changeId"]});
        self.visit(Method::Post, "/events/undo", &input)
    }

    pub fn exported(&mut self, calendar: Option<&str>) -> Vec<u8> {
        let mut now = self.call(Method::Post, "/exports", &json!({"calendar": calendar}));
        let path = format!("/exports/{}", now["id"]);
        let mut share = -1.0;
        while now["share"].as_f64().unwrap() < 1.0 {
            assert!(now["share"].as_f64().unwrap() > share);
            share = now["share"].as_f64().unwrap();
            now = self.call(Method::Post, &path, &json!({}));
        }
        let Answer::Page(screen) = self.visit(Method::Get, &path, &json!({})) else {
            panic!("no file: {:?}", self.app.log());
        };
        let FileSource::Blob(id) = &screen.files[0].source else {
            panic!("not a blob");
        };
        let stand_ins = self.app.stand_ins();
        let (bytes, is_kept) = stand_ins.blob(id).unwrap();
        assert!(is_kept);
        bytes.to_vec()
    }

    pub fn events(&mut self, from: i64, to: i64) -> Vec<Value> {
        let found = self.read(&format!("/events?from={from}&to={to}"));
        found["events"].as_array().unwrap().clone()
    }
}
