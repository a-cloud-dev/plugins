use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use chat::matrix::wire::Carried;

use crate::kit::value;
use crate::programs::{Town, question, told};

struct Pier {
    town: Town,
    ada: String,
    ben: String,
    room: String,
}

impl Pier {
    fn new() -> Self {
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

    fn bare(&self) -> &str {
        self.room
            .trim_start_matches('!')
            .trim_end_matches(":cloud.test")
    }

    fn says(&mut self, transaction: &str, content: &Value) -> String {
        let line = format!("PUT /rooms/{}/send/m.room.message/{transaction}", self.room);
        let sent = self.town.does(&self.ada, &line, content);
        sent["event_id"].as_str().expect("an event").to_owned()
    }

    fn news(&mut self, since: &str) -> (Value, String) {
        let line = match since {
            "" => "GET /sync".to_owned(),
            mark => format!("GET /sync?since={mark}"),
        };
        let news = self.town.does(&self.ben, &line, &Value::Null);
        let next = news["next_batch"].as_str().expect("a mark").to_owned();
        (news["rooms"]["join"][&self.room].clone(), next)
    }

    fn visit(&mut self, method: Method, address: &str, input: &Value) -> Answer {
        self.town.app.sign_in("2", "Ben Okafor");
        self.town.app.visit(method, address, input)
    }
}

#[test]
fn a_file_goes_to_the_others_and_to_nobody_else() {
    let mut town = Town::new();
    let [ada, ben, cleo] = ["ada", "ben", "cleo"].map(|name| town.pass(name));
    let made = town.does(
        &ada,
        "POST /createRoom",
        &json!({"name": "Pier 3", "invite": ["@2:cloud.test"]}),
    );
    let room = made["room_id"].as_str().expect("a room").to_owned();
    town.does(&ben, &format!("POST /join/{room}"), &json!({}));
    let mut upload = question("POST /upload?filename=plan.txt", &Value::Null);
    upload.path = "/_matrix/media/v3/upload".to_owned();
    upload.media_type = "text/plain".to_owned();
    upload.body = b"08:00 Pier 3".to_vec();
    let address = told(&town.asked(&ada, &upload))["content_uri"].clone();
    let id = address
        .as_str()
        .expect("an address")
        .trim_start_matches("mxc://")
        .to_owned();
    let mut load = question("GET /", &Value::Null);
    load.path = format!("/_matrix/client/v1/media/download/{id}");
    assert_eq!(town.asked(&ben, &load).status, 404);

    let letter = json!({"msgtype": "m.file", "body": "plan.txt", "url": address});
    town.does(
        &ada,
        &format!("PUT /rooms/{room}/send/m.room.message/one"),
        &letter,
    );
    assert!(
        matches!(town.asked(&ben, &load).body, Carried::Bytes(bytes) if bytes == b"08:00 Pier 3")
    );
    assert_eq!(town.asked(&cleo, &load).status, 404);
}

#[test]
fn a_program_and_the_page_write_in_the_same_room() {
    let mut pier = Pier::new();
    let (_, mark) = pier.news("");
    let words = json!({"msgtype": "m.text", "body": "Ben, the ferry is early", "m.mentions": {"user_ids": ["@2:cloud.test"]}});
    let event = pier.says("one", &words);
    assert_eq!(pier.says("one", &words), event);

    let address = format!("/c/{}", pier.bare());
    let Answer::Page(screen) = pier.visit(Method::Get, &address, &json!({})) else {
        panic!("no page");
    };
    assert!(screen.props.contains("the ferry is early"));
    let (room, mark) = pier.news(&mark);
    assert_eq!(room["timeline"]["events"].as_array().map(Vec::len), Some(1));
    assert_eq!(room["unread_notifications"]["highlight_count"], 1);

    let words = json!({"text": "I am on my way", "key": "k"});
    value(pier.visit(Method::Post, &format!("{address}/say"), &words));
    let (room, mark) = pier.news(&mark);
    let heard = &room["timeline"]["events"][0];
    assert_eq!(heard["content"]["body"], "I am on my way");
    assert_eq!(heard["sender"], "@2:cloud.test");
    assert_eq!(pier.news(&mark).1, mark);
}

#[test]
fn what_is_refused_leaves_nothing_behind() {
    let mut town = Town::new();
    let ada = town.pass("ada");
    let wanted = json!({"name": "Nobody", "invite": ["@2:cloud.test", "@ghost:cloud.test"]});
    let refused = town.asked(&ada, &question("POST /createRoom", &wanted));
    assert!(refused.status >= 400, "{}", told(&refused));
    let ben = town.pass("ben");
    for person in [ada, ben] {
        let news = town.does(&person, "GET /sync", &Value::Null);
        assert!(
            news["rooms"]["join"]
                .as_object()
                .is_none_or(|rooms| rooms.is_empty())
        );
        assert!(
            news["rooms"]["invite"]
                .as_object()
                .is_none_or(|rooms| rooms.is_empty())
        );
    }
}

#[test]
fn a_file_nobody_sent_is_given_back_after_a_day() {
    let mut pier = Pier::new();
    let addresses = ["kept.txt", "left.txt"].map(|name| {
        let mut upload = question(&format!("POST /upload?filename={name}"), &Value::Null);
        "/_matrix/media/v3/upload".clone_into(&mut upload.path);
        upload.body = name.as_bytes().to_vec();
        told(&pier.town.asked(&pier.ada, &upload))["content_uri"].clone()
    });
    pier.says(
        "one",
        &json!({"msgtype": "m.file", "body": "kept.txt", "url": addresses[0]}),
    );
    let aged = r#"UPDATE "brought" SET "at" = "at" - interval '2 days'"#;
    pier.town
        .app
        .run(|| acloud::db::statement(aged).execute())
        .expect("time goes by");
    pier.town.app.run_job("clean", "null").expect("it cleans");
    let found = addresses.map(|address| {
        let id = address
            .as_str()
            .expect("an address")
            .trim_start_matches("mxc://");
        let mut load = question("GET /", &Value::Null);
        load.path = format!("/_matrix/client/v1/media/download/{id}");
        pier.town.asked(&pier.ada, &load).status
    });
    assert_eq!(found, [200, 404]);
}

#[test]
fn a_group_keeps_the_name_as_it_was_written() {
    let mut pier = Pier::new();
    let line = format!("PUT /rooms/{}/state/m.room.name", pier.room);
    let ada = pier.ada.clone();
    pier.town
        .does(&ada, &line, &json!({"name": "Harbour tours 2027"}));
    let (room, _) = pier.news("");
    let told = room.to_string();
    assert!(told.contains("Harbour tours 2027"), "{told}");
}
