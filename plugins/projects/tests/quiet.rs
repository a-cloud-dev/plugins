#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::json;
use common::{ANNA, BEN, MIA, World, doc};

fn told(w: &mut World, issue: i64, words: &str) -> usize {
    w.act(ANNA);
    let before = w.app.stand_ins().notifications.len();
    let body = json!({"body": doc(words)});
    w.send(&format!("/issue/{issue}/comments"), body);
    let held = w.app.stand_ins();
    let sent = held.notifications[before..].iter();
    sent.flat_map(|(to, _)| to)
        .filter(|to| *to == "ben")
        .count()
}

#[test]
fn a_person_hears_only_what_they_chose() {
    let mut w = World::new();
    w.project("LOUD");
    w.project("CALM");
    for key in ["LOUD", "CALM"] {
        w.member(key, BEN, "member");
    }
    let (loud, calm) = (w.issue("LOUD", "One"), w.issue("CALM", "Two"));
    let project = w.read("/CALM")["id"].as_i64().unwrap();
    assert_eq!(told(&mut w, loud, "for @Ben"), 1);

    w.act(BEN);
    assert_eq!(w.read("/quiet"), json!({"kinds": [], "projects": []}));
    let unknown = json!({"kinds": ["everything"]});
    assert_eq!(w.app.put("/quiet", &unknown).status, 422);
    let chosen = w.app.put("/quiet", &json!({"projects": [project]}));
    assert_eq!(w.ok(chosen)["projects"], json!([project]));
    assert_eq!(told(&mut w, calm, "for @Ben"), 0);
    assert_eq!(told(&mut w, loud, "for @Ben"), 1);

    w.act(BEN);
    let chosen = w.app.put("/quiet", &json!({"kinds": ["mentioned"]}));
    assert_eq!(w.ok(chosen)["projects"], json!([]));
    assert_eq!(told(&mut w, loud, "for @Ben"), 0);
    assert_eq!(told(&mut w, calm, "for @Ben"), 0);

    w.act(MIA);
    let foreign = json!({"projects": [project]});
    assert_eq!(w.app.put("/quiet", &foreign).status, 404);
    assert_eq!(w.read("/quiet"), json!({"kinds": [], "projects": []}));
}
