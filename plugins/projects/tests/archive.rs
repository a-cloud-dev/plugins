use crate::common::{ANNA, BEN, World};
use acloud::serde_json::{Value, json};

fn found(w: &mut World, query: &str) -> Vec<String> {
    let query = query.replace(' ', "%20").replace('=', "%3D");
    let page = w.read(&format!("/search?q={query}"));
    let issues = page["issues"].as_array().unwrap().iter();
    issues
        .map(|issue| issue["key"].as_str().unwrap().to_owned())
        .collect()
}

fn patch(w: &mut World, id: i64, change: &Value) -> u16 {
    w.app.patch(&format!("/issue/{id}"), change).status
}

struct Rope {
    kept: i64,
    gone: i64,
    below: i64,
}

fn archived() -> (World, Rope) {
    let mut w = World::new();
    w.project("ARC");
    w.member("ARC", BEN, "member");
    let (kept, gone) = (w.issue("ARC", "Kept"), w.issue("ARC", "Old rope"));
    let subtask = w.named("ARC", "types", "Subtask");
    let below = json!({"typeId": subtask, "summary": "Cut it", "parentId": gone});
    let below = w.send("/ARC/issues", below)["id"].as_i64().unwrap();
    w.act(BEN);
    assert_eq!(patch(&mut w, gone, &json!({"archived": true})), 403);
    w.act(ANNA);
    assert_eq!(patch(&mut w, gone, &json!({"archived": true})), 200);
    (w, Rope { kept, gone, below })
}

#[test]
fn an_archived_issue_leaves_every_list_with_what_is_below_it() {
    let (mut w, _) = archived();
    assert_eq!(found(&mut w, "project = ARC"), ["ARC-1"]);
    assert_eq!(found(&mut w, "text ~ rope"), Vec::<String>::new());
    assert_eq!(
        found(&mut w, "archived is not empty ORDER BY key"),
        ["ARC-2", "ARC-3"]
    );
    assert_eq!(
        found(
            &mut w,
            "archived is not empty AND summary ~ rope OR key = ARC-1 ORDER BY key"
        ),
        ["ARC-1", "ARC-2"]
    );
    let board = w.read("/ARC/board");
    assert_eq!(board["issues"].as_array().unwrap().len(), 1);
    assert_eq!(w.read("/ARC/backlog")["total"], 1);
    assert_eq!(w.read("/quick?q=rope"), json!([]));
}

#[test]
fn an_archived_issue_cannot_be_changed_until_restored() {
    let (mut w, Rope { kept, gone, below }) = archived();
    let shown = w.read(&format!("/issue/{gone}"));
    assert_eq!(
        (&shown["issue"]["archived"], &shown["mayEdit"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(patch(&mut w, gone, &json!({"summary": "New"})), 422);
    assert_eq!(patch(&mut w, below, &json!({"summary": "New"})), 422);
    let done = w.named("ARC", "statuses", "Done");
    let step = w
        .app
        .post(&format!("/issue/{gone}/move"), &json!({"statusId": done}));
    assert_eq!(step.status, 422);
    assert_eq!(patch(&mut w, gone, &json!({"archived": false})), 200);
    assert_eq!(found(&mut w, "project = ARC").len(), 3);
    assert_eq!(patch(&mut w, gone, &json!({"summary": "New"})), 200);

    let many = json!({"ids": [kept, gone], "patch": {"archived": true}});
    assert_eq!(w.send("/issue/bulk", many)["changed"], 2);
    assert_eq!(found(&mut w, "project = ARC"), Vec::<String>::new());
    assert_eq!(w.app.delete(&format!("/issue/{gone}")).status, 204);
}
