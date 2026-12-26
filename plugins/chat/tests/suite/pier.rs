use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::programs::Town;

pub struct Pier {
    pub town: Town,
    pub ada: String,
    pub ben: String,
    pub room: String,
}

impl Pier {
    pub fn new() -> Self {
        let mut town = Town::new();
        let [ada, ben] = ["ada", "ben"].map(|name| town.pass(name));
        let wanted = json!({"name": "Pier 3", "invite": ["@2:cloud.test"]});
        let made = town.does(&ada, "POST /createRoom", &wanted);
        let room = made["room_id"].as_str().expect("a room").to_owned();
        town.does(&ben, &format!("POST /join/{room}"), &json!({}));
        Self {
            town,
            ada,
            ben,
            room,
        }
    }

    pub fn bare(&self) -> &str {
        self.room
            .trim_start_matches('!')
            .trim_end_matches(":cloud.test")
    }

    pub fn says(&mut self, transaction: &str, content: &Value) -> String {
        let line = format!("PUT /rooms/{}/send/m.room.message/{transaction}", self.room);
        let sent = self.town.does(&self.ada, &line, content);
        sent["event_id"].as_str().expect("an event").to_owned()
    }

    pub fn news(&mut self, since: &str) -> (Value, String) {
        let line = match since {
            "" => "GET /sync".to_owned(),
            mark => format!("GET /sync?since={mark}"),
        };
        let news = self.town.does(&self.ben, &line, &Value::Null);
        let next = news["next_batch"].as_str().expect("a mark").to_owned();
        (news["rooms"]["join"][&self.room].clone(), next)
    }

    pub fn visit(&mut self, method: Method, address: &str, input: &Value) -> Answer {
        self.town.app.sign_in("2", "Ben Okafor");
        self.town.app.visit(method, address, input)
    }
}
