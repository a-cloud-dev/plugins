use crate::common::{ANNA, BEN, World};
use acloud::serde_json::{Value, json};

fn told(answer: &Value) -> [i64; 3] {
    ["changed", "stayed", "failed"].map(|name| answer[name].as_i64().unwrap_or(0))
}

#[test]
fn undo_leaves_what_another_person_changed_since() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let (one, two) = (w.issue("WEB", "One"), w.issue("WEB", "Two"));
    let given = json!({"patch": {"priority": 5, "dueDate": "2026-07-01"}});
    let mut change = given.clone();
    change["ids"] = json!([one, two]);
    w.send("/issue/bulk", change);

    w.act(BEN);
    w.send(
        "/issue/bulk",
        json!({"ids": [two], "patch": {"priority": 1}}),
    );

    w.act(ANNA);
    let undo =
        json!({"ids": [one, two], "patch": {"priority": 3, "dueDate": null}, "given": given});
    let answer = w.send("/issue/bulk", undo);
    assert_eq!(told(&answer), [1, 1, 0]);
    let mut kept = |id: i64| {
        let issue = w.read(&format!("/issue/{id}"))["issue"].clone();
        (issue["priority"].clone(), issue["dueDate"].clone())
    };
    assert_eq!(kept(one), (json!(3), Value::Null));
    assert_eq!(kept(two), (json!(1), json!("2026-07-01")));
}

#[test]
fn undo_of_status_label_and_archive_looks_at_each_of_them() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "One");
    let todo = w.named("WEB", "statuses", "To Do");
    let done = w.named("WEB", "statuses", "Done");
    let mut undo = |back: Value, given: Value| {
        let mut asked = back;
        asked["ids"] = json!([one]);
        asked["given"] = given;
        told(&w.send("/issue/bulk", asked))
    };
    assert_eq!(
        undo(json!({"statusId": todo}), json!({"statusId": done})),
        [0, 1, 0]
    );
    assert_eq!(
        undo(json!({"removeLabel": "sea"}), json!({"addLabel": "sea"})),
        [0, 1, 0]
    );
    assert_eq!(
        undo(json!({"addLabel": "sea"}), json!({"removeLabel": "sea"})),
        [1, 0, 0]
    );
    assert_eq!(
        undo(json!({"removeLabel": "sea"}), json!({"addLabel": "sea"})),
        [1, 0, 0]
    );
    assert_eq!(
        undo(
            json!({"patch": {"archived": false}}),
            json!({"patch": {"archived": true}})
        ),
        [0, 1, 0]
    );
}

#[test]
fn undo_tells_nothing_about_an_issue_one_may_not_see() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "One");
    w.act(BEN);
    let ask = |id: i64| json!({"ids": [id], "patch": {"priority": 3}, "given": {"patch": {"priority": 5}}});
    let hidden = w.send("/issue/bulk", ask(one));
    let missing = w.send("/issue/bulk", ask(one + 1000));
    assert_eq!(told(&hidden), [0, 0, 1]);
    assert_eq!(hidden, missing);
}

#[test]
fn undo_works_after_the_person_given_has_left_the_project() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let one = w.issue("WEB", "One");
    let given = json!({"patch": {"assigneeId": BEN.0}});
    w.send(
        "/issue/bulk",
        json!({"ids": [one], "patch": {"assigneeId": BEN.0}}),
    );
    let members = w.read("/WEB/members");
    let share = members
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["userId"] == BEN.0)
        .unwrap()["id"]
        .clone();
    let left = w.app.delete(&format!("/WEB/members/{share}"));
    w.ok(left);
    let undo = json!({"ids": [one], "patch": {"assigneeId": null}, "given": given});
    assert_eq!(told(&w.send("/issue/bulk", undo)), [1, 0, 0]);
}

#[test]
fn undo_opens_an_issue_only_while_its_result_is_the_usual_one() {
    let mut w = World::new();
    w.project("WEB");
    let (one, two) = (w.issue("WEB", "One"), w.issue("WEB", "Two"));
    let todo = w.named("WEB", "statuses", "To Do");
    let done = w.named("WEB", "statuses", "Done");
    w.send("/issue/bulk", json!({"ids": [one, two], "statusId": done}));
    w.send(
        "/issue/bulk",
        json!({"ids": [two], "patch": {"resolution": "Duplicate"}}),
    );
    let undo = |to: i64| json!({"ids": [one, two], "statusId": to, "given": {"statusId": done}});
    assert_eq!(told(&w.send("/issue/bulk", undo(done))), [2, 0, 0]);
    assert_eq!(told(&w.send("/issue/bulk", undo(todo))), [1, 1, 0]);
    let kept = w.read(&format!("/issue/{two}"));
    assert_eq!(kept["resolution"], "Duplicate");
}

#[test]
fn undo_of_reopening_brings_back_the_result_and_its_day() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "One");
    let todo = w.named("WEB", "statuses", "To Do");
    let done = w.named("WEB", "statuses", "Done");
    w.send("/issue/bulk", json!({"ids": [one], "statusId": done}));
    w.send(
        "/issue/bulk",
        json!({"ids": [one], "patch": {"resolution": "Duplicate"}}),
    );
    w.app
        .run(|| {
            acloud::db::statement(
                r#"UPDATE "activity" SET "at" = 1000 WHERE "field" = 'resolution'"#,
            )
            .execute()
        })
        .unwrap();
    w.send("/issue/bulk", json!({"ids": [one], "statusId": todo}));
    let undo = json!({"ids": [one], "statusId": done, "given": {"statusId": todo}});
    assert_eq!(told(&w.send("/issue/bulk", undo)), [1, 0, 0]);
    let kept = w.read(&format!("/issue/{one}"));
    assert_eq!(kept["resolution"], "Duplicate");
    assert_eq!(w.found("resolved < 2000-01-01"), ["WEB-1"]);
}

#[test]
fn undo_of_an_own_field_leaves_what_was_written_since() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "One");
    w.send(
        "/WEB/config",
        json!({"action": "addField", "name": "Berth", "kind": "text", "options": []}),
    );
    let field = w.named("WEB", "fields", "Berth").to_string();
    let write = |text: Value| json!({"values": {&field: text}});
    w.send(
        "/issue/bulk",
        json!({"ids": [one], "patch": write(json!("A"))}),
    );
    let undo =
        json!({"ids": [one], "patch": write(Value::Null), "given": {"patch": write(json!("A"))}});
    w.send(
        "/issue/bulk",
        json!({"ids": [one], "patch": write(json!("B"))}),
    );
    assert_eq!(told(&w.send("/issue/bulk", undo.clone())), [0, 1, 0]);
    w.send(
        "/issue/bulk",
        json!({"ids": [one], "patch": write(json!("A"))}),
    );
    assert_eq!(told(&w.send("/issue/bulk", undo)), [1, 0, 0]);
}
