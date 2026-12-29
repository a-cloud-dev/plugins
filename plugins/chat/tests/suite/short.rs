use acloud::serde_json::{Value, json};
use chat::matrix::wire::Reply;

use crate::pier::Pier;
use crate::programs::{question, told};

const BEN: &str = "@2:cloud.test";

struct Phone {
    pier: Pier,
    connection: &'static str,
}

fn wanted(limit: u32) -> Value {
    let facts = json!([
        ["m.room.name", ""],
        ["m.room.member", "$ME"],
        ["m.room.member", "$LAZY"]
    ]);
    let on = json!({"enabled": true});
    json!({
        "lists": {"all": {"ranges": [[0, 9]], "required_state": facts, "timeline_limit": limit}},
        "extensions": {"to_device": on, "e2ee": on, "account_data": on, "receipts": on, "typing": on},
    })
}

impl Phone {
    fn new() -> Self {
        Self {
            pier: Pier::new(),
            connection: "list",
        }
    }

    fn ask(&mut self, position: &str, body: &Value) -> Reply {
        let mut body = body.clone();
        body["conn_id"] = json!(self.connection);
        let mut ask = question("POST /sync", &body);
        "/_matrix/client/unstable/org.matrix.simplified_msc3575/sync".clone_into(&mut ask.path);
        ask.query = match position {
            "" => "timeout=20000".to_owned(),
            position => format!("timeout=20000&pos={position}"),
        };
        self.pier.town.asked(&self.pier.ben, &ask)
    }

    fn hears(&mut self, position: &str, body: &Value) -> (Value, String) {
        let reply = self.ask(position, body);
        let answer = told(&reply);
        assert_eq!(reply.status, 200, "{answer}");
        let next = answer["pos"].as_str().expect("a position").to_owned();
        (answer, next)
    }
}

fn says(text: &str) -> Value {
    json!({"msgtype": "m.text", "body": text})
}

#[test]
fn first_come_the_rooms_as_they_were_asked_for() {
    let mut phone = Phone::new();
    let room = phone.pier.room.clone();
    phone.pier.says("1", &says("The boat leaves at nine"));
    let (first, _) = phone.hears("", &wanted(5));
    assert_eq!(first["lists"]["all"]["count"], 1);
    let shown = &first["rooms"][&room];
    assert_eq!(
        [&shown["initial"], &shown["name"], &shown["is_dm"]],
        [&json!(true), &json!("Pier 3"), &json!(false)]
    );
    assert_eq!(shown["notification_count"], 1);
    assert_eq!(shown["joined_count"], 2);
    let facts = shown["required_state"].as_array().expect("facts");
    assert!(facts.iter().any(|fact| fact["state_key"] == BEN));
    assert!(facts.iter().all(|fact| fact["type"] != "m.room.create"));
    let general = first["extensions"]["account_data"]["global"].as_array();
    assert!(general.is_some_and(|all| all.iter().any(|one| one["type"] == "m.push_rules")));
}

#[test]
fn later_only_what_is_new_comes_and_a_repeated_question_gets_it_again() {
    let mut phone = Phone::new();
    let room = phone.pier.room.clone();
    let (_, position) = phone.hears("", &wanted(5));
    let quiet = phone.ask(&position, &json!({}));
    assert_eq!(quiet.wait, Some(20_000));
    assert_eq!(told(&quiet)["pos"], json!(position));

    phone.pier.says("2", &says("At ten"));
    let reply = phone.ask(&position, &json!({}));
    assert_eq!(reply.wait, None);
    let news = told(&reply)["rooms"][&room].clone();
    assert_eq!(news["initial"], false);
    assert_eq!(news["num_live"], 1);
    let timeline = news["timeline"].as_array().expect("events");
    assert_eq!(timeline.len(), 1);
    assert_eq!(timeline[0]["content"]["body"], "At ten");
    let again = told(&phone.ask(&position, &json!({})));
    assert_eq!(again["rooms"][&room], news);
}

#[test]
fn opening_a_room_brings_more_of_it() {
    let mut phone = Phone::new();
    let room = phone.pier.room.clone();
    for number in 0..6 {
        let text = format!("Boat {number}");
        phone.pier.says(&number.to_string(), &says(&text));
    }
    let (first, position) = phone.hears("", &wanted(1));
    let shown = &first["rooms"][&room];
    assert_eq!(shown["timeline"].as_array().map(Vec::len), Some(1));
    assert_eq!(shown["limited"], true);
    let more = json!({"room_subscriptions": {(room.clone()): {
        "timeline_limit": 4, "required_state": [["m.room.create", ""]],
    }}});
    let (opened, next) = phone.hears(&position, &more);
    let shown = &opened["rooms"][&room];
    assert_eq!(shown["timeline"].as_array().map(Vec::len), Some(4));
    assert_eq!(shown["initial"], false);
    assert_eq!(shown["unstable_expanded_timeline"], true);
    let facts = shown["required_state"].as_array().expect("facts");
    assert!(facts.iter().any(|fact| fact["type"] == "m.room.create"));
    let (after, _) = phone.hears(&next, &json!({}));
    assert_eq!(after["rooms"], json!({}));
}

#[test]
fn typing_and_reading_come_once() {
    let mut phone = Phone::new();
    let (room, ada) = (phone.pier.room.clone(), phone.pier.ada.clone());
    let (_, position) = phone.hears("", &wanted(1));
    let line = format!("PUT /rooms/{room}/typing/@1:cloud.test");
    let typing = json!({"typing": true, "timeout": 5000});
    phone.pier.town.does(&ada, &line, &typing);
    let (news, next) = phone.hears(&position, &json!({}));
    let shown = &news["extensions"]["typing"]["rooms"][&room]["content"]["user_ids"];
    assert_eq!(shown, &json!(["@1:cloud.test"]));
    assert_eq!(news["rooms"], json!({}));
    let quiet = phone.ask(&next, &json!({}));
    assert_eq!(quiet.wait, Some(20_000));
}

#[test]
fn leaving_ends_a_room_and_lists_can_be_narrowed() {
    let mut phone = Phone::new();
    let (room, ben) = (phone.pier.room.clone(), phone.pier.ben.clone());
    let mut narrow = wanted(1);
    narrow["lists"]["direct"] = json!({"ranges": [[0, 9]], "filters": {"is_dm": true}});
    let (first, position) = phone.hears("", &narrow);
    assert_eq!(first["lists"]["direct"]["count"], 0);
    let line = format!("POST /rooms/{room}/leave");
    phone.pier.town.does(&ben, &line, &json!({}));
    let (news, next) = phone.hears(&position, &json!({}));
    let gone = &news["rooms"][&room];
    assert_eq!(gone["timeline"][0]["content"]["membership"], "leave");
    assert_eq!(phone.hears(&next, &json!({})).0["rooms"], json!({}));
}

#[test]
fn each_connection_keeps_its_own_place() {
    let mut phone = Phone::new();
    let (_, list) = phone.hears("", &wanted(1));
    phone.connection = "keys";
    let extra = json!({"extensions": {"to_device": {"enabled": true}, "e2ee": {"enabled": true}}});
    let (_, mut keys) = phone.hears("", &extra);
    assert_eq!(phone.ask(&list, &json!({})).status, 400);
    let mark = keys.clone();
    let ada = phone.pier.ada.clone();
    let device = json!({"device_keys": {"user_id": BEN, "device_id": "DEVICE1", "keys": {}}});
    let ben = phone.pier.ben.clone();
    let line = format!("PUT /rooms/{}/state/m.room.encryption", phone.pier.room);
    let how = json!({"algorithm": "m.megolm.v1.aes-sha2"});
    phone.pier.town.does(&ada, &line, &how);
    phone.pier.town.does(&ben, "POST /keys/upload", &device);
    for number in 0..12 {
        let post = json!({"messages": {BEN: {"*": {"number": number}}}});
        let line = format!("PUT /sendToDevice/m.dummy/{number}");
        phone.pier.town.does(&ada, &line, &post);
        let (news, next) = phone.hears(&keys, &json!({}));
        let mail = &news["extensions"]["to_device"];
        assert_eq!(mail["events"].as_array().map(Vec::len), Some(1));
        assert_eq!(mail["events"][0]["content"]["number"], number);
        let taken = json!({"extensions": {"to_device": {"since": mail["next_batch"]}}});
        keys = phone.hears(&next, &taken).1;
    }
    let forgotten = phone.ask(&mark, &json!({}));
    assert_eq!(told(&forgotten)["errcode"], "M_UNKNOWN_POS");
    phone.connection = "list";
    assert_eq!(phone.ask(&list, &json!({})).status, 200);
}
