use std::cell::RefCell;

use acloud::serde_json::{Value, json};
use chat::matrix::wire::Ask;

use crate::city::{City, PASSWORD};
use crate::dialogue::{answer_of, ask};

const CLIENT: &str = "/_matrix/client/v3";

struct Town {
    city: RefCell<City>,
    ada: String,
    ben: String,
}

impl Town {
    fn new() -> Self {
        let mut town = Self {
            city: RefCell::new(City::default()),
            ada: String::new(),
            ben: String::new(),
        };
        town.ada = town.signed_in("ada");
        town.ben = town.signed_in("ben");
        town
    }

    fn signed_in(&self, name: &str) -> String {
        let body = json!({"type": "m.login.password", "user": name, "password": PASSWORD});
        let pass = self.does("", "POST /login", &body);
        pass["access_token"].as_str().expect("a token").to_owned()
    }

    fn asked(&self, token: &str, line: &str, body: &str) -> (u16, Value, Option<u64>) {
        let (method, target) = line.split_once(' ').expect("a method and a path");
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let whole = Ask {
            method: method.to_owned(),
            path: [CLIENT, path].concat(),
            query: query.to_owned(),
            media_type: "application/json".to_owned(),
            body: body.as_bytes().to_vec(),
            stored: None,
        };
        let reply = ask(&self.city, token, &whole);
        (reply.status, answer_of(&reply), reply.wait)
    }

    fn does(&self, token: &str, line: &str, body: &Value) -> Value {
        let (status, answer, _) = self.asked(token, line, &body.to_string());
        assert_eq!(status, 200, "{line}: {answer}");
        answer
    }

    fn sees(&self, token: &str, line: &str) -> Value {
        let (status, answer, _) = self.asked(token, line, "");
        assert_eq!(status, 200, "{line}: {answer}");
        answer
    }

    fn refused(&self, token: &str, line: &str, body: &str) -> (u16, String) {
        let (status, answer, _) = self.asked(token, line, body);
        let code = answer["errcode"].as_str().unwrap_or_default();
        (status, code.to_owned())
    }

    fn room(&self) -> String {
        let made = self.does(
            &self.ada,
            "POST /createRoom",
            &json!({"name": "Pier", "invite": ["@2:cloud.test"]}),
        );
        let room = made["room_id"].as_str().expect("a room").to_owned();
        self.does(&self.ben, &format!("POST /join/{room}"), &json!({}));
        room
    }

    fn says(&self, room: &str, text: &str) -> String {
        self.sends(room, &json!({"msgtype": "m.text", "body": text}))
    }

    fn sends(&self, room: &str, content: &Value) -> String {
        let number = self.city.borrow().clock;
        let line = format!("PUT /rooms/{room}/send/m.room.message/t{number}");
        let sent = self.does(&self.ada, &line, content);
        sent["event_id"].as_str().expect("an event").to_owned()
    }
}

fn bodies(events: &Value) -> Vec<&str> {
    let all = events.as_array().expect("a list");
    all.iter()
        .filter_map(|event| event["content"]["body"].as_str())
        .collect()
}

#[test]
fn whoever_does_not_belong_is_refused() {
    let town = Town::new();
    let room = town.room();
    let cleo = town.signed_in("cleo");
    let missing = |code: &str| (404, code.to_owned());
    assert_eq!(
        town.refused("", "GET /sync", ""),
        (401, "M_MISSING_TOKEN".to_owned())
    );
    for line in [
        format!("GET /rooms/{room}/messages"),
        format!("GET /rooms/{room}/state"),
        format!("GET /rooms/{room}/members"),
        format!("POST /rooms/{room}/join"),
        format!("PUT /rooms/{room}/typing/@3:cloud.test"),
    ] {
        assert_eq!(town.refused(&cleo, &line, "{}").0, 403, "{line}");
    }
    let elsewhere = "GET /rooms/!room1:else.where/state";
    assert_eq!(
        town.refused(&town.ada, elsewhere, ""),
        missing("M_NOT_FOUND")
    );
    assert_eq!(
        town.refused(&town.ada, "GET /nonsense", ""),
        missing("M_UNRECOGNIZED")
    );
    let theirs = "PUT /user/@2:cloud.test/account_data/x";
    assert_eq!(town.refused(&town.ada, theirs, "{}").0, 403);
}

#[test]
fn broken_questions_get_a_plain_answer() {
    let town = Town::new();
    let room = town.room();
    let send = format!("PUT /rooms/{room}/send/m.room.message/x");
    let code = |code: &str| (400, code.to_owned());
    assert_eq!(
        town.refused(&town.ada, &send, "{broken"),
        code("M_NOT_JSON")
    );
    assert_eq!(
        town.refused(&town.ada, &send, "{}"),
        code("M_MISSING_PARAM")
    );
    assert_eq!(
        town.refused(&town.ada, "GET /sync?since=n99", ""),
        code("M_UNKNOWN_POS")
    );
    assert_eq!(
        town.refused(&town.ada, "GET /sync?since=%", ""),
        code("M_UNKNOWN_POS")
    );
    let from = format!("GET /rooms/{room}/messages?from=later");
    assert_eq!(town.refused(&town.ada, &from, ""), code("M_INVALID_PARAM"));
    let secret = json!({"initial_state": [{"type": "m.room.encryption", "content": {}}]});
    let refused = town.refused(&town.ada, "POST /createRoom", &secret.to_string());
    assert_eq!(refused.0, 403);
}

#[test]
fn a_program_that_was_away_long_gets_the_newest_and_a_way_back() {
    let town = Town::new();
    let room = town.room();
    let first = town.sees(&town.ben, "GET /sync");
    let since = first["next_batch"].as_str().expect("a mark");
    for number in 0..30 {
        town.says(&room, &format!("line {number}"));
    }
    let after = town.sees(&town.ben, &format!("GET /sync?since={since}"));
    let timeline = &after["rooms"]["join"][&room]["timeline"];
    assert_eq!(timeline["limited"], true);
    let shown = bodies(&timeline["events"]);
    assert_eq!(
        (shown.len(), shown[0], shown[19]),
        (20, "line 10", "line 29")
    );
    let back = timeline["prev_batch"].as_str().expect("a way back");
    let line = format!("GET /rooms/{room}/messages?dir=b&limit=10&from={back}");
    let older = town.sees(&town.ben, &line);
    let older = bodies(&older["chunk"]);
    assert_eq!((older.len(), older[0], older[9]), (10, "line 9", "line 0"));
}

#[test]
fn nothing_is_lost_or_told_twice_from_mark_to_mark() {
    let town = Town::new();
    let room = town.room();
    let mut since = String::new();
    let mut told: Vec<String> = Vec::new();
    for number in 0..12 {
        for more in 0..number % 4 {
            town.says(&room, &format!("{number}-{more}"));
        }
        let answer = town.sees(&town.ben, &format!("GET /sync{since}"));
        let events = &answer["rooms"]["join"][&room]["timeline"]["events"];
        if !events.is_null() {
            told.extend(bodies(events).into_iter().map(str::to_owned));
        }
        since = format!("?since={}", answer["next_batch"].as_str().expect("a mark"));
    }
    let said: Vec<String> = (0..12)
        .flat_map(|number| (0..number % 4).map(move |more| format!("{number}-{more}")))
        .collect();
    assert_eq!(told, said);
}

#[test]
fn only_a_program_with_nothing_new_waits() {
    let town = Town::new();
    let room = town.room();
    let (_, first, wait) = town.asked(&town.ben, "GET /sync?timeout=30000", "");
    assert_eq!(wait, None);
    let line = format!(
        "GET /sync?timeout=90000&since={}",
        first["next_batch"].as_str().expect("a mark")
    );
    let (_, quiet, wait) = town.asked(&town.ben, &line, "");
    assert_eq!(
        (wait, &quiet["next_batch"]),
        (Some(30_000), &first["next_batch"])
    );
    town.does(
        &town.ada,
        &format!("PUT /rooms/{room}/typing/@1:cloud.test"),
        &json!({"typing": true}),
    );
    let (_, news, wait) = town.asked(&town.ben, &line, "");
    assert_eq!(wait, None);
    let brief = &news["rooms"]["join"][&room]["ephemeral"]["events"][0];
    assert_eq!(brief["content"]["user_ids"], json!(["@1:cloud.test"]));
    let rule = format!("PUT /pushrules/global/override/{room}");
    town.does(&town.ben, &rule, &json!({"actions": []}));
    let next = news["next_batch"].as_str().expect("a mark");
    let line = format!("GET /sync?timeout=90000&since={next}");
    let (_, rules, wait) = town.asked(&town.ben, &line, "");
    assert_eq!(wait, None);
    let kinds = rules["account_data"]["events"].to_string();
    assert!(kinds.contains("m.push_rules") && kinds.contains(&room));
}

#[test]
fn answers_and_threads_keep_what_they_belong_to() {
    let town = Town::new();
    let room = town.room();
    let first = town.says(&room, "Who has the keys?");
    let old = json!({
        "msgtype": "m.text",
        "body": "> <@1:cloud.test> Who has the keys?\n\nBen has them",
        "m.relates_to": {"m.in_reply_to": {"event_id": first}},
    });
    let answer = town.sends(&room, &old);
    let shown = town.sees(&town.ben, &format!("GET /rooms/{room}/event/{answer}"));
    assert_eq!(shown["content"]["body"], "Ben has them");
    let quoted = "/content/m.relates_to/m.in_reply_to/event_id";
    assert_eq!(shown.pointer(quoted), Some(&json!(first)));
    let plain = json!({
        "msgtype": "m.text",
        "body": "In the drawer",
        "m.relates_to": {"rel_type": "m.thread", "event_id": first, "is_falling_back": true,
            "m.in_reply_to": {"event_id": answer}},
    });
    let inside = town.sends(&room, &plain);
    let shown = town.sees(&town.ben, &format!("GET /rooms/{room}/event/{inside}"));
    let relation = &shown["content"]["m.relates_to"];
    assert_eq!(relation["event_id"], json!(first));
    assert_eq!(relation["is_falling_back"], true);
    let found = town.sees(&town.ben, &format!("GET /rooms/{room}/threads"));
    let thread = &found["chunk"][0]["unsigned"]["m.relations"]["m.thread"];
    assert_eq!(
        (&thread["count"], &found["chunk"][0]["event_id"]),
        (&json!(1), &json!(first))
    );
}

#[test]
fn a_private_read_mark_is_not_shown_to_others() {
    let town = Town::new();
    let room = town.room();
    let event = town.says(&room, "Read me quietly");
    let mark = |kind: &str| {
        let line = format!("POST /rooms/{room}/receipt/{kind}/{event}");
        town.does(&town.ben, &line, &json!({}));
        let all = town.sees(&town.ada, "GET /sync");
        all["rooms"]["join"][&room]["ephemeral"].to_string()
    };
    assert!(!mark("m.read.private").contains("@2:cloud.test"));
    let counts =
        town.sees(&town.ben, "GET /sync")["rooms"]["join"][&room]["unread_notifications"].clone();
    assert_eq!(counts["notification_count"], 0);
    assert!(mark("m.read").contains("@2:cloud.test"));
}

#[test]
fn lazy_programs_get_only_who_speaks() {
    let town = Town::new();
    let room = town.room();
    let filter = "%7B%22room%22%3A%7B%22state%22%3A%7B%22lazy_load_members%22%3Atrue%7D%2C%22timeline%22%3A%7B%22limit%22%3A1%7D%7D%7D";
    town.does(
        &town.ada,
        &format!("POST /rooms/{room}/invite"),
        &json!({"user_id": "@3:cloud.test"}),
    );
    town.says(&room, "Welcome");
    let known = |line: &str| {
        let all = town.sees(&town.ben, line);
        let state = all["rooms"]["join"][&room]["state"]["events"].clone();
        let events = state.as_array().expect("state").clone();
        let people = events.iter().filter(|one| one["type"] == "m.room.member");
        people
            .map(|one| one["state_key"].as_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        known(&format!("GET /sync?filter={filter}")),
        ["@1:cloud.test", "@2:cloud.test"]
    );
    assert_eq!(known("GET /sync").len(), 3);
}
