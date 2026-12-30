use crate::kit::{Kit, card, value};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn undo(kit: &mut Kit) -> Value {
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    value(kit.post("/undo", json!({"step": step})))
}

#[test]
fn the_last_action_can_be_taken_back() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund", "job": "Cook"}));
    kit.put(&format!("/c/{id}"), json!({"patch": {"job": "Pilot"}}));
    assert_eq!(undo(&mut kit), json!({"restored": 1, "skipped": 0}));
    assert_eq!(kit.person(id)["fields"]["job"], "Cook");
    assert_eq!(kit.props("/")["frame"]["undo"], Value::Null);
    kit.post("/delete", json!({"ids": [id]}));
    let found = kit.props("/")["frame"]["undo"].clone();
    assert_eq!(
        (&found["action"], &found["count"]),
        (&json!("deleted"), &json!(1))
    );
    undo(&mut kit);
    assert_eq!(kit.names("/"), ["Ida Lund"]);
}

#[test]
fn undo_leaves_alone_what_somebody_changed_since() {
    let mut kit = Kit::start();
    kit.names("/");
    kit.phone_adds("p1", &card("p1", "Ida Lund", ""));
    let id = kit.id("Ida Lund");
    kit.put("/star", json!({"ids": [id], "on": true}));
    kit.phone_changes("p1", |text| Some(text.replace("Lund", "Holm")));
    assert_eq!(undo(&mut kit), json!({"restored": 0, "skipped": 1}));
    assert_eq!(kit.names("/"), ["Ida Holm"]);
}

#[test]
fn the_bin_also_holds_what_a_phone_deleted() {
    let mut kit = Kit::start();
    kit.names("/");
    kit.phone_adds("p1", &card("p1", "Ida Lund", "NOTE:oboe"));
    kit.names("/");
    kit.phone_changes("p1", |_| None);
    let rows = kit.props("/bin")["events"]["rows"].clone();
    assert_eq!(rows[0]["name"], "Ida Lund");
    assert_eq!(rows[0]["mine"], false);
    let before = kit.data(&format!("/history/{}", rows[0]["id"]));
    assert_eq!(before["fields"]["notes"], "oboe");
    let done = value(kit.post("/restore", json!({"ids": [rows[0]["id"]]})));
    assert_eq!(done["restored"], 1);
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    assert_eq!(kit.props("/bin")["events"]["total"], 0);
}

#[test]
fn the_bin_can_be_emptied() {
    let mut kit = Kit::start();
    let ids = [
        kit.create(json!({"name": "A B"})),
        kit.create(json!({"name": "C D"})),
    ];
    kit.post("/delete", json!({"ids": ids}));
    let rows = kit.props("/bin")["events"]["rows"].clone();
    kit.delete("/bin", json!({"ids": [rows[0]["id"]]}));
    assert_eq!(kit.props("/bin")["events"]["total"], 1);
    assert_eq!(kit.delete("/bin", json!({"ids": null})), Answer::Done);
    assert_eq!(kit.props("/bin")["events"]["total"], 0);
}

#[test]
fn everything_can_go_back_to_an_earlier_time() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund", "job": "Cook"}));
    let gone = kit.create(json!({"name": "Ben Cole"}));
    let at = acloud::Timestamp::now();
    std::thread::sleep(std::time::Duration::from_millis(20));
    kit.put(&format!("/c/{id}"), json!({"patch": {"job": "Pilot"}}));
    kit.put(&format!("/c/{id}"), json!({"patch": {"job": "Baker"}}));
    kit.post("/delete", json!({"ids": [gone]}));
    kit.create(json!({"name": "Mia Moor"}));
    let done = value(kit.post("/restore/time", json!({"at": at})));
    assert_eq!(done, json!({"restored": 3, "skipped": 0}));
    assert_eq!(kit.names("/"), ["Ben Cole", "Ida Lund"]);
    assert_eq!(kit.person(id)["fields"]["job"], "Cook");
}

#[test]
fn a_contact_has_its_own_history() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund", "job": "Cook"}));
    kit.put(&format!("/c/{id}"), json!({"patch": {"job": "Pilot"}}));
    kit.create(json!({"name": "Ben Cole"}));
    let events = kit.data(&format!("/c/{id}/history"));
    assert_eq!(events["total"], 2);
    assert_eq!(events["rows"][0]["who"], "Ada Berg");
    kit.post("/restore", json!({"ids": [events["rows"][0]["id"]]}));
    assert_eq!(kit.person(id)["fields"]["job"], "Cook");
}

#[test]
fn an_action_on_many_is_one_line_of_the_history_and_is_undone_as_a_whole() {
    let mut kit = Kit::start();
    let text = "Ida Lund\nTom Berg\nMira Holt";
    kit.post("/many", json!({"text": text}));
    let rows = kit.props("/history")["deeds"]["rows"].clone();
    assert_eq!(rows.as_array().map(Vec::len), Some(1));
    assert_eq!(
        (&rows[0]["count"], &rows[0]["action"]),
        (&json!(3), &json!("created"))
    );
    let done = value(kit.post("/undo", json!({"step": rows[0]["step"]})));
    assert_eq!(done["restored"], 3);
    let rows = kit.props("/history")["deeds"]["rows"].clone();
    assert_eq!(
        (&rows[1]["undone"], &rows[0]["action"]),
        (&json!(true), &json!("undone"))
    );
    assert!(kit.names("/").is_empty());
}

#[test]
fn undo_does_not_bring_back_what_somebody_deleted_since() {
    let mut kit = Kit::start();
    kit.names("/");
    kit.phone_adds("p1", &card("p1", "Ida Lund", ""));
    let id = kit.id("Ida Lund");
    kit.put("/star", json!({"ids": [id], "on": true}));
    kit.phone_changes("p1", |_| None);
    assert_eq!(undo(&mut kit)["restored"], 0);
    assert!(kit.names("/").is_empty());
}

#[test]
fn undo_of_a_deletion_leaves_out_what_came_back_and_was_deleted_again() {
    let mut kit = Kit::start();
    kit.names("/");
    kit.phone_adds("p1", &card("p1", "Ida Lund", ""));
    let id = kit.id("Ida Lund");
    kit.post("/delete", json!({"ids": [id]}));
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    kit.phone_adds("p1", &card("p1", "Ida Lund", ""));
    kit.phone_changes("p1", |_| None);
    let done = value(kit.post("/undo", json!({"step": step})));
    assert_eq!(
        (&done["restored"], &done["skipped"]),
        (&json!(0), &json!(1))
    );
    assert!(kit.names("/").is_empty());
}

#[test]
fn undo_of_a_move_does_not_bring_back_what_was_deleted_in_the_new_book() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    kit.post("/books", json!({"name": "Harbour"}));
    let books = kit.props("/books")["frame"]["books"].clone();
    kit.post("/move", json!({"ids": [id], "book": books[1]["id"]}));
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    kit.post("/delete", json!({"ids": [id]}));
    let done = value(kit.post("/undo", json!({"step": step})));
    assert_eq!(done["restored"], 0);
    assert!(kit.names("/").is_empty());
}
