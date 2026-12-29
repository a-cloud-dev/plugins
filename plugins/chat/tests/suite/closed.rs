use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Office, go, refused, value};

pub const DEVICE: &str = "PAGEAAAAAAAA";

pub fn permitted() -> Office {
    let mut office = Office::start();
    office.allow_sealed();
    office
}

pub fn sealed(office: &mut Office, other: &str) -> String {
    let key = office.key();
    let wanted = json!({"people": [other], "sealed": true, "key": key});
    go(office.post("/talk", wanted))
}

pub fn asks(office: &mut Office, device: &str, line: &str, body: &Value) -> Value {
    let (method, path) = line.split_once(' ').expect("a method and a path");
    let ask = json!({"device": device, "method": method, "path": path, "body": body});
    value(office.post("/sealed/ask", ask))
}

pub fn news(office: &mut Office, device: &str, more: &Value) -> Value {
    let mut wanted = json!({"device": device, "label": "Chrome, Mac", "taken": 0, "rings": {}});
    for (name, one) in more.as_object().into_iter().flatten() {
        wanted[name] = one.clone();
    }
    value(office.post("/sealed/news", wanted))
}

pub fn locks(office: &mut Office, person: &str, device: &str) {
    let user = format!("@{person}:cloud.example.com");
    let keys = json!({"device_keys": {"user_id": user, "device_id": device, "algorithms": [], "keys": {}, "signatures": {}}});
    office.be(person);
    news(office, device, &json!({}));
    assert_eq!(
        asks(office, device, "POST keys/upload", &keys)["status"],
        200
    );
}

#[test]
fn an_encrypted_chat_stands_beside_the_open_one() {
    let mut office = permitted();
    let open = go(office.post("/talk", json!({"people": ["ben"], "key": "open"})));
    let closed = sealed(&mut office, "ben");
    assert_ne!(open, closed);
    assert_eq!(sealed(&mut office, "ben"), closed);
    assert_eq!(sealed(office.be("ben"), "ada"), closed);

    let shown = office.props(&closed);
    assert_eq!(shown["room"]["encrypted"], true);
    assert_eq!(shown["head"]["can_send"], false);
    let lock = &shown["head"]["sealed"];
    assert_eq!(lock["me"], "@ben:cloud.example.com");
    assert_eq!(lock["people"].as_array().expect("people").len(), 2);
    let room = closed.trim_start_matches("/c/");
    assert_eq!(lock["room"], format!("!{room}:cloud.example.com"));
    assert_eq!(office.props(&open)["head"]["sealed"], Value::Null);
}

#[test]
fn only_where_it_is_permitted_and_with_one_other_person() {
    let mut office = Office::start();
    let wanted = |people: Value| json!({"people": people, "sealed": true, "key": "one"});
    assert_eq!(refused(&office.post("/talk", wanted(json!(["ben"])))), 403);
    let way = office.there("");
    let way = way.trim_end_matches('/');
    assert_eq!(office.props(way)["frame"]["sealing"], Value::Null);
    office.allow_sealed();
    assert_eq!(
        office.props(way)["frame"]["sealing"],
        "@ada:cloud.example.com"
    );
    for people in [json!(["ben", "cleo"]), json!(["ada"])] {
        assert_eq!(refused(&office.post("/talk", wanted(people))), 422);
    }
}

#[test]
fn a_sealed_message_reaches_the_page_as_it_was_sent_and_nobody_else() {
    let mut office = permitted();
    let way = sealed(&mut office, "ben");
    let room = office.props(&way)["head"]["sealed"]["room"].clone();
    let line = format!(
        "PUT rooms/{}/send/m.room.encrypted/one",
        room.as_str().expect("a room")
    );
    let content = json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": "AwgAEn"});
    news(&mut office, DEVICE, &json!({}));
    let sent = asks(&mut office, DEVICE, &line, &content);
    assert_eq!(sent["status"], 200, "{sent}");

    let shown = office.be("ben").props(&way);
    let last = shown["messages"].as_array().expect("messages").last();
    let last = last.expect("a message");
    assert_eq!(
        (&last["kind"], &last["text"]),
        (&json!("encrypted"), &json!(""))
    );
    let told: Value =
        acloud::serde_json::from_str(last["sealed"].as_str().expect("the sealed part"))
            .expect("JSON");
    assert_eq!(told["ciphertext"], "AwgAEn");
    let bare = way.trim_start_matches("/c/");
    let asked = json!({"room": bare, "before": null});
    let step = value(office.post("/sealed/back", asked.clone()));
    assert_eq!(step["messages"][0]["id"], last["id"]);
    assert_eq!(step["before"], Value::Null);
    let place = json!({"room": bare, "places": [last["cursor"], 999_999]});
    let found = value(office.post("/sealed/found", place.clone()));
    assert_eq!(found["messages"].as_array().expect("one").len(), 1);
    office.be("cleo");
    assert_eq!(refused(&office.post("/sealed/back", asked)), 404);
    assert_eq!(refused(&office.post("/sealed/found", place)), 404);
    assert_eq!(office.be("cleo").status(&way), 404);
    news(&mut office, "PAGECCCCCCCC", &json!({}));
    let foreign = asks(&mut office, "PAGECCCCCCCC", &line, &content);
    assert_eq!(foreign["status"], 403, "{foreign}");
}

#[test]
fn the_way_for_keys_is_no_way_for_anything_else() {
    let mut office = permitted();
    news(&mut office, DEVICE, &json!({}));
    for line in [
        "POST createRoom",
        "GET sync",
        "GET joined_rooms",
        "POST logout/all",
        "PUT user/@ada:cloud.example.com/account_data/m.direct",
        "GET keys/../joined_rooms",
        "GET keys%2F..%2Fsync",
        "PUT rooms/!x:cloud.example.com/send/m.room.message/one",
        "DELETE room_keys/version/1",
    ] {
        let (method, path) = line.split_once(' ').expect("a line");
        let ask = json!({"device": DEVICE, "method": method, "path": path, "body": {}});
        assert_eq!(refused(&office.post("/sealed/ask", ask)), 422, "{line}");
    }
    for device in [
        "",
        "short",
        "PAGE",
        "DEVICE1",
        "PAGE/../../X",
        "PAGEäöüäöüäöü",
    ] {
        let ask = json!({"device": device, "method": "POST", "path": "keys/query", "body": {}});
        assert_eq!(refused(&office.post("/sealed/ask", ask)), 422, "{device}");
    }
}

#[test]
fn news_name_who_changed_and_what_waits_until_it_is_taken() {
    let mut office = permitted();
    sealed(&mut office, "ben");
    locks(&mut office, "ada", DEVICE);
    let first = news(&mut office, DEVICE, &json!({}));
    assert_eq!(
        first["changed"],
        json!(["@ada:cloud.example.com", "@ben:cloud.example.com"])
    );
    let rings = first["rings"].clone();
    let calm = news(&mut office, DEVICE, &json!({"rings": rings}));
    assert_eq!(calm["changed"], json!([]));

    locks(&mut office, "ben", "PAGEBBBBBBBB");
    let post = json!({"messages": {"@ada:cloud.example.com": {DEVICE: {"word": "hello"}}}});
    let line = "PUT sendToDevice/m.room.encrypted/one";
    asks(&mut office, "PAGEBBBBBBBB", line, &post);
    office.be("ada");
    for _ in 0..2 {
        let heard = news(&mut office, DEVICE, &json!({"rings": rings}));
        assert_eq!(heard["changed"], json!(["@ben:cloud.example.com"]));
        assert_eq!(heard["toDevice"][0]["content"]["word"], "hello");
    }
    let next = news(&mut office, DEVICE, &json!({}))["taken"].clone();
    let heard = news(&mut office, DEVICE, &json!({"taken": next}));
    assert_eq!(heard["toDevice"], json!([]));
}

#[test]
fn a_removed_device_is_told_and_gets_nothing_any_more() {
    let mut office = permitted();
    sealed(&mut office, "ben");
    locks(&mut office, "ada", DEVICE);
    locks(&mut office, "ada", "PAGEOTHERONE");
    let listed = value(office.post("/sealed/devices", json!({})));
    let names: Vec<&Value> = listed["devices"]
        .as_array()
        .expect("devices")
        .iter()
        .map(|one| &one["label"])
        .collect();
    assert_eq!(names, ["Chrome, Mac", "Chrome, Mac"]);

    let foreign = json!({"device": DEVICE});
    assert_eq!(
        refused(
            &office
                .be("ben")
                .post("/sealed/devices/end", foreign.clone())
        ),
        404
    );
    let ended = office.be("ada").post("/sealed/devices/end", foreign);
    assert_eq!(ended, Answer::Done);
    let wanted = json!({"device": DEVICE, "label": "", "taken": 0, "rings": {}});
    assert_eq!(value(office.post("/sealed/news", wanted))["ended"], true);
    let ask = json!({"device": DEVICE, "method": "POST", "path": "keys/query", "body": {}});
    assert_eq!(refused(&office.post("/sealed/ask", ask)), 422);

    let query =
        json!({"device_keys": {"@ada:cloud.example.com": [], "@cleo:cloud.example.com": []}});
    let left = asks(&mut office, "PAGEOTHERONE", "POST keys/query", &query);
    let without = &left["body"]["device_keys"]["@cleo:cloud.example.com"];
    assert_eq!(
        *without,
        json!({}),
        "an unanswered person is asked for again"
    );
    let left = &left["body"]["device_keys"]["@ada:cloud.example.com"];
    assert_eq!(left.as_object().expect("devices").len(), 1);
}

#[test]
fn who_lost_everything_can_begin_anew_and_others_see_it() {
    let mut office = permitted();
    sealed(&mut office, "ben");
    locks(&mut office, "ada", DEVICE);
    let user = "@ada:cloud.example.com";
    let key = |id: &str| json!({"master_key": {"user_id": user, "usage": ["master"], "keys": {format!("ed25519:{id}"): id}}});
    let line = "POST keys/device_signing/upload";
    let has_keys = |office: &mut Office| office.props("/people")["frame"]["has_keys"].clone();
    assert_eq!(has_keys(&mut office), false);
    assert_eq!(asks(&mut office, DEVICE, line, &key("one"))["status"], 200);
    assert_eq!(has_keys(&mut office), true);
    assert_eq!(asks(&mut office, DEVICE, line, &key("two"))["status"], 401);

    assert_eq!(office.post("/sealed/anew", json!({})), Answer::Done);
    locks(&mut office, "ada", "PAGESECONDONE");
    let made = asks(&mut office, "PAGESECONDONE", line, &key("two"));
    assert_eq!(made["status"], 200);
    let query = json!({"device_keys": {user: []}});
    let found = asks(&mut office, "PAGESECONDONE", "POST keys/query", &query);
    let found = &found["body"];
    assert_eq!(found["master_keys"][user]["keys"]["ed25519:two"], "two");
    let devices = found["device_keys"][user].as_object().expect("devices");
    assert_eq!(devices.len(), 1);
}

#[test]
fn keys_belong_to_the_first_lasting_address_for_ever() {
    let mut office = Office::start();
    let sealing = |office: &mut Office| office.props("/people")["frame"]["sealing"].clone();
    office.permit_sealed();
    for address in ["http://127.0.0.1:8080", "https://cloud.example.test"] {
        office.app.set_cloud_address(address);
        assert_eq!(sealing(&mut office), Value::Null);
    }
    office
        .app
        .set_cloud_address("https://First.example.org:8443");
    assert_eq!(sealing(&mut office), "@ada:first.example.org");
    office.app.set_cloud_address("https://second.example.org");
    assert_eq!(sealing(&mut office), "@ada:first.example.org");
}
