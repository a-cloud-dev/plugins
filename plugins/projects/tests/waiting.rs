use crate::common::*;
use acloud::serde_json::{Value, json};

fn say(w: &mut World, issue: i64, text: &str) {
    w.send(
        &format!("/issue/{issue}/comments"),
        json!({"body": doc(text)}),
    );
}

fn waiting(w: &mut World) -> Vec<(String, bool)> {
    let work = w.read("/");
    let list = work["waiting"].as_array().unwrap().clone();
    let one = |entry: &Value| {
        (
            entry["key"].as_str().unwrap().to_owned(),
            entry["mentioned"].as_bool().unwrap(),
        )
    };
    list.iter().map(one).collect()
}

#[test]
fn a_question_waits_until_it_is_answered() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.member("WEB", MIA, "member");
    let ids: Vec<i64> = ["Mine", "Named", "Foreign"]
        .iter()
        .map(|name| w.issue("WEB", name))
        .collect();
    let mine = w
        .app
        .patch(&format!("/issue/{}", ids[0]), &json!({"assigneeId": "ben"}));
    w.ok(mine);
    say(&mut w, ids[0], "How far is it?");
    say(&mut w, ids[1], "What do you think, @Ben?");
    say(&mut w, ids[2], "Nothing for anybody, see a@b");
    w.act(BEN);
    let both = [("WEB-2".to_owned(), true), ("WEB-1".to_owned(), false)];
    assert_eq!(waiting(&mut w), both);
    say(&mut w, ids[1], "Good");
    assert_eq!(waiting(&mut w), both[1..]);
    w.act(MIA);
    assert_eq!(waiting(&mut w), []);
    w.act(ANNA);
    assert_eq!(waiting(&mut w), []);
}

#[test]
fn a_comment_for_administrators_and_a_locked_issue_do_not_show() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let id = w.issue("WEB", "One");
    let inner = json!({"body": doc("Only for us, @Ben"), "audience": 3});
    w.send(&format!("/issue/{id}/comments"), inner);
    w.act(BEN);
    assert_eq!(waiting(&mut w), []);
    w.act(ANNA);
    say(&mut w, id, "Now @Ben");
    let level = json!({"action": "setSecurity", "level": {"name": "Few", "people": ["anna"]}});
    w.send("/WEB/config", level);
    let few = w.named("WEB", "security", "Few");
    w.act(BEN);
    assert_eq!(waiting(&mut w).len(), 1);
    w.act(ANNA);
    let locked = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"securityId": few}));
    w.ok(locked);
    w.act(BEN);
    assert_eq!(waiting(&mut w), []);
}

#[test]
fn what_is_due_within_a_week_stands_apart() {
    let mut w = World::new();
    w.project("WEB");
    for (name, due) in [
        ("Late", Some("2020-01-01")),
        ("Far", Some("2090-01-01")),
        ("Open", None),
    ] {
        let id = w.issue("WEB", name);
        let change = json!({"assigneeId": "anna", "dueDate": due});
        let response = w.app.patch(&format!("/issue/{id}"), &change);
        w.ok(response);
    }
    let work = w.read("/");
    assert_eq!(keys(&work["due"]), ["WEB-1"]);
    assert_eq!(work["assigned"].as_array().unwrap().len(), 3);
}

fn picked(label: &str) -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph", "content": [
        {"type": "text", "text": "Please look, "},
        {"type": "mention", "attrs": {"userId": 1, "label": label}},
        {"type": "text", "text": " and @Ben"},
    ]}]})
}

#[test]
fn a_person_picked_from_the_list_is_told_and_named_in_full() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let ada = ("ada", "Ada O'Berg (Harbour)");
    w.app.stand_ins().add_person(ada.0, ada.1);
    w.member("WEB", ada, "member");
    let id = w.issue("WEB", "One");
    for label in ["Ada O'Berg (Harbour)", "@AdaO'Berg(Harbour)"] {
        let before = w.app.stand_ins().notifications.len();
        w.send(
            &format!("/issue/{id}/comments"),
            json!({"body": picked(label)}),
        );
        let told: Vec<String> = w.app.stand_ins().notifications[before..]
            .iter()
            .flat_map(|(to, _)| to.clone())
            .collect();
        assert_eq!(told, ["ada", "ben"], "{label}");
        w.act(ada);
        assert_eq!(waiting(&mut w), [("WEB-1".to_owned(), true)], "{label}");
        w.act(ANNA);
    }
    w.act(ada);
    let text = w.read("/")["waiting"][0]["text"].clone();
    assert_eq!(text, "Please look, @AdaO'Berg(Harbour) and @Ben");
}

#[test]
fn what_was_said_before_an_import_waits_for_nobody() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let sheet = "Summary,Assignee,Comment\nPier,ben,How far is it?\n";
    let made = w.send("/WEB/import", json!({"csv": sheet, "statuses": false}));
    assert_eq!(made["failed"], json!([]), "{made}");
    w.act(BEN);
    assert_eq!(waiting(&mut w), []);
    w.act(ANNA);
    let id = w.read("/WEB/issues/WEB-1")["issue"]["id"].as_i64().unwrap();
    say(&mut w, id, "And now?");
    w.act(BEN);
    assert_eq!(waiting(&mut w), [("WEB-1".to_owned(), false)]);
}
