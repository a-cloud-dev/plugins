#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::{BEN, World};

fn keys(list: &Value) -> Vec<String> {
    let rows = list.as_array().unwrap().iter();
    rows.map(|row| row["key"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn an_epic_and_a_version_tell_what_is_done_and_what_is_left() {
    let mut w = World::new();
    w.project("GTH");
    let (epic_type, task) = (
        w.named("GTH", "types", "Epic"),
        w.named("GTH", "types", "Task"),
    );
    let done = w.named("GTH", "statuses", "Done");
    let epic = w.send(
        "/GTH/issues",
        json!({"typeId": epic_type, "summary": "New pier"}),
    )["id"]
        .as_i64()
        .unwrap();
    w.send(
        "/GTH/config",
        json!({"action": "addVersion", "name": "Summer", "description": ""}),
    );
    let version = w.named("GTH", "versions", "Summer");
    let drafts = [
        json!({"typeId": task, "summary": "Order wood", "points": 3, "parentId": epic, "versionIds": [version], "statusId": done}),
        json!({"typeId": task, "summary": "Paint", "points": 5, "parentId": epic}),
        json!({"typeId": task, "summary": "Open", "versionIds": [version]}),
    ];
    for draft in drafts {
        w.send("/GTH/issues", draft);
    }
    let found = w.read("/GTH/reports?kind=epic")["gathered"].clone();
    assert_eq!(found["chosen"], json!(epic));
    assert_eq!(found["choices"][0]["name"], "New pier");
    assert_eq!(
        (keys(&found["done"]), keys(&found["open"])),
        (vec!["GTH-2".to_owned()], vec!["GTH-3".to_owned()])
    );
    let totals = &found["totals"];
    assert_eq!(
        (&totals["points"], &totals["pointsDone"], &totals["recent"]),
        (&json!(8.0), &json!(3.0), &json!(1))
    );
    assert!(found["ready"].is_i64());
    let found = w.read(&format!("/GTH/reports?kind=version&sprint={version}"))["gathered"].clone();
    assert_eq!(keys(&found["open"]), ["GTH-4"]);
    assert_eq!(found["totals"]["unestimated"], json!(1));

    let backlog = w.read(&format!("/GTH/backlog?version={version}"));
    assert_eq!(keys(&backlog["issues"]), ["GTH-4"]);
    assert_eq!(backlog["total"], json!(1));
    w.act(BEN);
    assert_eq!(w.get("/GTH/reports?kind=epic").status, 404);
}
