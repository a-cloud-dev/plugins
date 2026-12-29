use acloud::serde_json::{Value, json};

use crate::closed::{DEVICE, asks, news, permitted, sealed};
use crate::kit::{Office, refused, value};

fn says(
    office: &mut Office,
    way: &str,
    key: &str,
    (words, about): (&str, Option<&Value>),
) -> Value {
    let room = way.trim_start_matches("/c/");
    let line = format!("PUT rooms/!{room}:cloud.example.com/send/m.room.encrypted/{key}");
    let mut content = json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": words});
    if let Some(about) = about {
        let event = format!("${}", about.as_str().expect("an id"));
        content["m.relates_to"] = json!({"rel_type": "m.replace", "event_id": event});
    }
    asks(office, DEVICE, &line, &content)
}

fn begun() -> (Office, String, Value) {
    let mut office = permitted();
    let way = sealed(&mut office, "ben");
    news(&mut office, DEVICE, &json!({}));
    assert_eq!(
        says(&mut office, &way, "one", ("AwgOLD", None))["status"],
        200
    );
    let first = said(&mut office, &way)[0].clone();
    (office, way, first)
}

fn said(office: &mut Office, way: &str) -> Vec<Value> {
    let shown = office.props(way)["messages"]
        .as_array()
        .expect("messages")
        .clone();
    shown
        .into_iter()
        .filter(|one| one["kind"] == "encrypted")
        .collect()
}

fn changed(office: &mut Office, way: &str, after: u64) -> Vec<Value> {
    let asked = json!({"room": way.trim_start_matches("/c/"), "after": after});
    let step = value(office.post("/sealed/changed", asked));
    step["messages"].as_array().expect("messages").clone()
}

#[test]
fn a_changed_message_comes_with_its_newest_words_and_counts_once() {
    let (mut office, way, first) = begun();
    office.be("ben").props(&way);
    office.be("ada");
    for (key, words) in [("two", "AwgNEW"), ("three", "AwgNEWEST")] {
        assert_eq!(
            says(&mut office, &way, key, (words, Some(&first["id"])))["status"],
            200
        );
    }
    says(&mut office, &way, "four", ("AwgLAST", None));

    let all = said(&mut office, &way);
    assert_eq!(all.len(), 2);
    let change = all[0]["change"]["sealed"].as_str().expect("the change");
    assert!(change.contains("AwgNEWEST"), "{change}");
    assert_eq!(all[1]["change"], Value::Null);

    let room = way.trim_start_matches("/c/");
    let asked = json!({"room": room, "places": [first["cursor"]]});
    let found = value(office.post("/sealed/found", asked));
    assert_eq!(found["messages"][0]["change"], all[0]["change"]);

    let since = changed(&mut office, &way, 0);
    assert_eq!(since.len(), 1);
    assert_eq!(since[0]["id"], first["id"]);
    let last = since[0]["change"]["cursor"].as_u64().expect("a place");
    assert!(changed(&mut office, &way, last).is_empty());
}

#[test]
fn only_its_writer_changes_a_message() {
    let (mut office, way, first) = begun();
    assert_eq!(
        says(&mut office, &way, "two", ("AwgNEW", Some(&first["id"])))["status"],
        200
    );
    office.be("ben");
    news(&mut office, DEVICE, &json!({}));
    let foreign = says(
        &mut office,
        &way,
        "three",
        ("AwgFOREIGN", Some(&first["id"])),
    );
    assert_eq!(foreign["status"], 403, "{foreign}");
    let nowhere = says(
        &mut office,
        &way,
        "four",
        ("AwgNOWHERE", Some(&json!("nothing"))),
    );
    assert_eq!(nowhere["status"], 404, "{nowhere}");
    let all = said(&mut office, &way);
    let change = all[0]["change"]["sealed"].as_str().expect("the change");
    assert!(change.contains("AwgNEW\""), "{change}");
}

#[test]
fn a_deleted_message_takes_its_changes_with_it() {
    let (mut office, way, first) = begun();
    says(&mut office, &way, "two", ("AwgNEW", Some(&first["id"])));
    let key = office.key();
    let gone = office.post(
        &format!("{way}/remove"),
        json!({"event": first["id"], "key": key}),
    );
    assert_eq!(refused(&gone), 200);
    assert!(changed(&mut office, &way, 0).is_empty());
    let left: (i64,) = office
        .app
        .run(|| {
            acloud::db::statement(r#"SELECT count(*) FROM "said" WHERE "text" LIKE '%Awg%'"#).one()
        })
        .expect("the log is read")
        .expect("a number");
    assert_eq!(left.0, 0);
}
