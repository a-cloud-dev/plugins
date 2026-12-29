use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use chat::matrix::wire::Carried;

use crate::pier::Pier;
use crate::programs::{Town, question, told};

const ADA: &str = "@1:cloud.test";
const BEN: &str = "@2:cloud.test";

fn sealed() -> Pier {
    let mut pier = Pier::new();
    let line = format!("PUT /rooms/{}/state/m.room.encryption", pier.room);
    let ada = pier.ada.clone();
    let how = json!({"algorithm": "m.megolm.v1.aes-sha2"});
    pier.town.does(&ada, &line, &how);
    pier
}

fn sync(town: &mut Town, person: &str, since: &str) -> (Value, String) {
    let line = match since {
        "" => "GET /sync".to_owned(),
        mark => format!("GET /sync?since={mark}"),
    };
    let news = town.does(person, &line, &Value::Null);
    let next = news["next_batch"].as_str().expect("a mark").to_owned();
    (news, next)
}

fn device(user: &str, device: &str, key: &str) -> Value {
    json!({"device_keys": {"user_id": user, "device_id": device, "algorithms": [], "keys": {format!("ed25519:{device}"): key}, "signatures": {}}})
}

fn seal(pier: &mut Pier, transaction: &str) -> String {
    let line = format!(
        "PUT /rooms/{}/send/m.room.encrypted/{transaction}",
        pier.room
    );
    let content = json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": "AwgAEn"});
    let ada = pier.ada.clone();
    let sent = pier.town.does(&ada, &line, &content);
    sent["event_id"].as_str().expect("an event").to_owned()
}

#[test]
fn a_sealed_room_takes_only_sealed_messages() {
    let mut pier = sealed();
    let event = seal(&mut pier, "one");
    assert_eq!(seal(&mut pier, "one"), event);
    let (room, _) = pier.news("");
    let heard = room["timeline"]["events"].as_array().expect("events");
    let last = heard.last().expect("a message");
    assert_eq!(last["type"], "m.room.encrypted");
    assert_eq!(last["content"]["ciphertext"], "AwgAEn");
    assert_eq!(room["unread_notifications"]["notification_count"], 1);

    let line = format!("PUT /rooms/{}/send/m.room.message/two", pier.room);
    let words = json!({"msgtype": "m.text", "body": "In plain words"});
    let refused = pier.town.asked(&pier.ada, &question(&line, &words));
    assert_eq!(refused.status, 409);

    let address = format!("/c/{}", pier.bare());
    let Answer::Page(screen) = pier.visit(Method::Get, &address, &json!({})) else {
        panic!("no page");
    };
    assert!(screen.props.contains(r#""kind":"encrypted""#));
    assert!(screen.props.contains("AwgAEn"));
    assert!(screen.props.contains(r#""text":"""#));
}

#[test]
fn a_file_of_a_sealed_message_goes_with_it() {
    let mut pier = sealed();
    let mut upload = question("POST /upload", &Value::Null);
    "/_matrix/media/v3/upload".clone_into(&mut upload.path);
    upload.body = vec![7, 7, 7];
    let address = told(&pier.town.asked(&pier.ada, &upload))["content_uri"].clone();
    let id = address
        .as_str()
        .expect("an address")
        .trim_start_matches("mxc://");
    let mut load = question("GET /", &Value::Null);
    load.path = format!("/_matrix/client/v1/media/download/{id}");
    let cleo = pier.town.pass("cleo");
    assert_eq!(pier.town.asked(&pier.ben, &load).status, 404);

    let event = seal(&mut pier, "one");
    let found = pier.town.asked(&pier.ben, &load);
    assert!(matches!(found.body, Carried::Bytes(bytes) if bytes == [7, 7, 7]));
    let open = json!({"name": "Pier 4", "invite": ["@3:cloud.test"]});
    let ada = pier.ada.clone();
    let made = pier.town.does(&ada, "POST /createRoom", &open);
    let join = format!("POST /join/{}", made["room_id"].as_str().expect("a room"));
    pier.town.does(&cleo, &join, &json!({}));
    assert_eq!(pier.town.asked(&cleo, &load).status, 404);

    let line = format!("PUT /rooms/{}/redact/{event}/two", pier.room);
    pier.town.does(&ada, &line, &json!({}));
    assert_eq!(pier.town.asked(&pier.ada, &load).status, 404);
}

#[test]
fn what_goes_to_a_device_arrives_until_it_is_taken() {
    let mut pier = sealed();
    let (ada, ben) = (pier.ada.clone(), pier.ben.clone());
    let cleo = pier.town.pass("cleo");
    let keys = device(BEN, "DEVICE1", "one");
    pier.town.does(&ben, "POST /keys/upload", &keys);
    let (_, mark) = sync(&mut pier.town, &ben, "");
    let line = "PUT /sendToDevice/m.room_key_request/";
    let post = |word: &str| json!({"messages": {BEN: {"*": {"word": word}}}});
    pier.town.does(&ada, &format!("{line}1"), &post("first"));
    pier.town
        .does(&cleo, &format!("{line}1"), &post("a stranger"));

    for _ in 0..2 {
        let (news, _) = sync(&mut pier.town, &ben, &mark);
        let post = news["to_device"]["events"].as_array().expect("post");
        assert_eq!(post.len(), 1);
        assert_eq!(post[0]["sender"], ADA);
        assert_eq!(post[0]["content"]["word"], "first");
    }
    let (_, next) = sync(&mut pier.town, &ben, &mark);
    pier.town.does(&ada, &format!("{line}2"), &post("second"));
    let (news, next) = sync(&mut pier.town, &ben, &next);
    assert_eq!(news["to_device"]["events"][0]["content"]["word"], "second");
    let (news, _) = sync(&mut pier.town, &ben, &next);
    assert_eq!(news["to_device"]["events"], json!([]));
}

#[test]
fn a_key_is_given_once_and_the_spare_one_after_that() {
    let mut pier = sealed();
    let (ada, ben) = (pier.ada.clone(), pier.ben.clone());
    let keys = json!({
        "one_time_keys": {"signed_curve25519:A": {"key": "a"}},
        "fallback_keys": {"signed_curve25519:F": {"key": "f", "fallback": true}},
    });
    let counts = pier.town.does(&ben, "POST /keys/upload", &keys);
    assert_eq!(counts["one_time_key_counts"]["signed_curve25519"], 1);
    let ask = json!({"one_time_keys": {BEN: {"DEVICE1": "signed_curve25519"}}});
    let given = [(); 3].map(|()| {
        let told = pier.town.does(&ada, "POST /keys/claim", &ask);
        let keys = &told["one_time_keys"][BEN]["DEVICE1"];
        let name = keys.as_object().and_then(|keys| keys.keys().next());
        name.cloned().unwrap_or_default()
    });
    assert_eq!(
        given,
        ["A", "F", "F"].map(|id| format!("signed_curve25519:{id}"))
    );
    let (news, _) = sync(&mut pier.town, &ben, "");
    assert_eq!(news["device_one_time_keys_count"]["signed_curve25519"], 0);
    assert_eq!(news["device_unused_fallback_key_types"], json!([]));
}

#[test]
fn a_new_key_of_somebody_near_is_news() {
    let mut pier = sealed();
    let (ada, ben) = (pier.ada.clone(), pier.ben.clone());
    let (_, mark) = sync(&mut pier.town, &ada, "");
    pier.town
        .does(&ben, "POST /keys/upload", &device(BEN, "DEVICE1", "one"));
    let (news, next) = sync(&mut pier.town, &ada, &mark);
    assert_eq!(news["device_lists"]["changed"], json!([BEN]));
    let line = format!("GET /keys/changes?from={mark}&to={next}");
    let changes = pier.town.does(&ada, &line, &Value::Null);
    assert_eq!(changes["changed"], json!([BEN]));
    pier.town
        .does(&ben, "POST /keys/upload", &device(BEN, "DEVICE1", "one"));
    assert_eq!(sync(&mut pier.town, &ada, &next).1, next);

    let strange = question("POST /keys/upload", &device(ADA, "DEVICE1", "one"));
    assert_eq!(pier.town.asked(&ben, &strange).status, 400);
}

#[test]
fn other_signing_keys_need_the_password() {
    let mut town = Town::new();
    let ada = town.pass("ada");
    let key = |id: &str| json!({"master_key": {"user_id": ADA, "usage": ["master"], "keys": {format!("ed25519:{id}"): id}}});
    let line = "POST /keys/device_signing/upload";
    town.does(&ada, line, &key("one"));
    town.does(&ada, line, &key("one"));
    let refused = town.asked(&ada, &question(line, &key("two")));
    assert_eq!(refused.status, 401);
    assert_eq!(told(&refused)["flows"][0]["stages"][0], "m.login.password");
    let ask = json!({"device_keys": {ADA: []}});
    let found = town.does(&ada, "POST /keys/query", &ask);
    assert_eq!(found["master_keys"][ADA]["keys"]["ed25519:one"], "one");
}

#[test]
fn the_backup_keeps_the_better_key() {
    let mut town = Town::new();
    let ada = town.pass("ada");
    let wanted = json!({"algorithm": "a", "auth_data": {"public_key": "p"}});
    let made = town.does(&ada, "POST /room_keys/version", &wanted);
    assert_eq!(made["version"], "1");
    let line = "/room_keys/keys/!r:cloud.test/%2FZ+x?version=";
    for (first, data) in [(5, "later"), (2, "early"), (9, "last")] {
        let key = json!({"first_message_index": first, "forwarded_count": 0, "is_verified": false, "session_data": data});
        let told = town.does(&ada, &format!("PUT {line}1"), &key);
        assert_eq!(told["count"], 1);
    }
    let all = town.does(&ada, "GET /room_keys/keys?version=1", &Value::Null);
    let key = &all["rooms"]["!r:cloud.test"]["sessions"]["/Z+x"];
    assert_eq!(key["session_data"], "early");
    let shown = town.does(&ada, "GET /room_keys/version", &Value::Null);
    assert_eq!(shown["etag"], "2");

    town.does(&ada, "POST /room_keys/version", &wanted);
    let refused = town.asked(&ada, &question(&format!("GET {line}1"), &Value::Null));
    assert_eq!(refused.status, 403);
    assert_eq!(told(&refused)["current_version"], "2");
    let ben = town.pass("ben");
    let foreign = town.asked(&ben, &question("GET /room_keys/version", &Value::Null));
    assert_eq!(foreign.status, 404);
}

#[test]
fn a_sealed_change_reaches_other_programs_and_does_not_ring() {
    let mut pier = sealed();
    let event = seal(&mut pier, "one");
    let line = format!("PUT /rooms/{}/send/m.room.encrypted/two", pier.room);
    let about = json!({"rel_type": "m.replace", "event_id": event});
    let content =
        json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": "AwgNEW", "m.relates_to": about});
    let ada = pier.ada.clone();
    let change = pier.town.does(&ada, &line, &content);
    assert_eq!(pier.town.does(&ada, &line, &content), change);

    let (room, _) = pier.news("");
    let heard = room["timeline"]["events"].as_array().expect("events");
    let last = heard.last().expect("the change");
    assert_eq!(last["type"], "m.room.encrypted");
    assert_eq!(last["event_id"], change["event_id"]);
    assert_eq!(last["content"]["m.relates_to"], about);
    assert_eq!(room["unread_notifications"]["notification_count"], 1);
    let edits = format!("GET /rooms/{}/relations/{event}/m.replace", pier.room);
    let edits = pier.town.does(&ada, &edits, &Value::Null);
    assert_eq!(edits["chunk"][0]["event_id"], change["event_id"]);
}
