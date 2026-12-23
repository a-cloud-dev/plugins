use crate::common::{ANNA, BEN, World};
use acloud::serde_json::{Value, json};

fn add(w: &mut World, kind: &str, query: &str) {
    let made = json!({"title": kind, "kind": kind, "query": query});
    w.send("/dashboard/gadgets", made);
}

fn harbour() -> World {
    let mut w = World::new();
    w.project("GAD");
    let ids = [w.issue("GAD", "One"), w.issue("GAD", "Two")];
    let version = json!({"action": "addVersion", "name": "Summer", "description": "", "releaseDate": "2027-02-01"});
    w.send("/GAD/config", version);
    let version = w.named("GAD", "versions", "Summer");
    let done = w.named("GAD", "statuses", "Done");
    for id in ids {
        let answer = w
            .app
            .patch(&format!("/issue/{id}"), &json!({"versionIds": [version]}));
        w.ok(answer);
    }
    w.send(
        &format!("/issue/{}/move", ids[0]),
        json!({"statusId": done}),
    );
    for kind in ["age", "resolution", "releases", "activity"] {
        add(&mut w, kind, "project = GAD");
    }
    w
}

#[test]
fn gadgets_tell_ages_releases_and_what_happened() {
    let mut w = harbour();
    let shown = w.read("/dashboard");
    for (at, issues) in [(0, 1), (1, 1)] {
        let weeks = shown[at]["days"].as_array().unwrap();
        assert_eq!((weeks.len(), &shown[at]["error"]), (8, &Value::Null));
        assert_eq!(weeks[7]["issues"], issues, "{weeks:?}");
        assert_eq!(
            (&weeks[7]["days"], &weeks[0]["days"]),
            (&json!(0.0), &Value::Null)
        );
    }
    let ahead = &shown[2]["ahead"][0];
    assert_eq!(
        (&ahead["name"], &ahead["projectKey"], &ahead["date"]),
        (&json!("Summer"), &json!("GAD"), &json!("2027-02-01"))
    );
    assert_eq!((&ahead["issues"], &ahead["done"]), (&json!(2), &json!(1)));
    let changes = shown[3]["changes"].as_array().unwrap();
    assert_eq!(changes[0]["key"], "GAD-1");
}

#[test]
fn a_shared_gadget_tells_strangers_nothing() {
    let mut w = harbour();
    let id = w.read("/dashboards")[0]["id"].as_i64().unwrap();
    w.send(
        &format!("/dashboards/{id}/shares"),
        json!({"userId": BEN.0}),
    );
    w.act(BEN);
    let shown = w.read(&format!("/dashboard?id={id}"));
    for (at, held) in [(0, "days"), (1, "days"), (2, "ahead"), (3, "changes")] {
        assert_eq!(shown[at]["total"], 0);
        let entries = shown[at][held].as_array().unwrap();
        assert!(entries.iter().all(|entry| entry["issues"] == 0), "{held}");
    }
    w.act(ANNA);
}

#[test]
fn a_text_is_no_query_and_has_an_end() {
    let mut w = World::new();
    add(&mut w, "note", "Stand-up at nine (quay 4");
    let shown = w.read("/dashboard");
    assert_eq!(shown[0]["gadget"]["query"], "Stand-up at nine (quay 4");
    assert_eq!(shown[0]["error"], Value::Null);
    let long = json!({"title": "T", "kind": "note", "query": "x".repeat(2001)});
    assert_eq!(w.app.post("/dashboard/gadgets", &long).status, 422);
}
