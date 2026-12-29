pub mod jira;

use acloud::http::Response;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;
use projects as _;

pub const ANNA: (&str, &str) = ("anna", "Anna");
pub const BEN: (&str, &str) = ("ben", "Ben");
pub const MIA: (&str, &str) = ("mia", "Mia");

const NINE: i64 = 9;

pub struct World {
    pub app: TestApp,
}

impl World {
    pub fn new() -> Self {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("test database");
        for (id, name) in [ANNA, BEN, MIA] {
            app.stand_ins().add_person(id, name);
        }
        app.sign_in(ANNA.0, ANNA.1);
        Self { app }
    }

    pub fn act(&mut self, who: (&str, &str)) {
        self.app.sign_in(who.0, who.1);
    }

    pub fn wake(&mut self, who: (&str, &str)) {
        let hour = acloud::Timestamp::now().unix_seconds().rem_euclid(86_400) / 3_600;
        let ahead = (NINE - hour + 12).rem_euclid(24) - 12;
        let zone = format!("Etc/GMT{:+}", -ahead);
        self.app.stand_ins().set_time_zone(who.0, &zone);
    }

    pub fn get(&mut self, address: &str) -> Response {
        self.app.get(address)
    }

    pub fn ok(&mut self, response: Response) -> Value {
        assert!(
            response.status < 300,
            "{} {}",
            response.status,
            String::from_utf8_lossy(&response.body)
        );
        response.json().unwrap_or(Value::Null)
    }

    pub fn read(&mut self, address: &str) -> Value {
        let response = self.app.get(address);
        self.ok(response)
    }

    pub fn send(&mut self, address: &str, body: Value) -> Value {
        let response = self.app.post(address, &body);
        self.ok(response)
    }

    pub fn put(&mut self, address: &str, body: Value) -> Value {
        let response = self.app.put(address, &body);
        self.ok(response)
    }

    pub fn project(&mut self, key: &str) -> i64 {
        let made = self.send("/", json!({"key": key, "name": key, "kind": "kanban"}));
        made["id"].as_i64().unwrap()
    }

    pub fn member(&mut self, key: &str, who: (&str, &str), role: &str) {
        self.put(
            &format!("/{key}/members"),
            json!({"userId": who.0, "role": role}),
        );
    }

    pub fn config(&mut self, key: &str) -> Value {
        self.read(&format!("/{key}/config"))
    }

    pub fn named(&mut self, key: &str, list: &str, name: &str) -> i64 {
        let config = self.config(key);
        config[list]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["name"] == name)
            .unwrap_or_else(|| panic!("no {name} in {list}"))["id"]
            .as_i64()
            .unwrap()
    }

    pub fn issue(&mut self, key: &str, summary: &str) -> i64 {
        let task = self.named(key, "types", "Task");
        let made = self.send(
            &format!("/{key}/issues"),
            json!({"typeId": task, "summary": summary}),
        );
        made["id"].as_i64().unwrap()
    }

    pub fn found(&mut self, query: &str) -> Vec<String> {
        let page = self.read(&format!("/search?q={}", encoded(query)));
        keys(&page["issues"])
    }
}

pub fn keys(issues: &Value) -> Vec<String> {
    issues
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["key"].as_str().unwrap().to_owned())
        .collect()
}

pub fn encoded(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

pub fn doc(text: &str) -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": text}]}]})
}
