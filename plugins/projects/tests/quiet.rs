use crate::common::{ANNA, BEN, MIA, World, doc};
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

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

#[test]
fn a_person_turns_the_keys_off_for_themselves_and_on_again() {
    let mut w = World::new();
    w.project("KEY");
    w.member("KEY", BEN, "viewer");
    let shown = |w: &mut World| {
        let page = w.app.visit(Method::Get, "/KEY/board", &json!({}));
        let Answer::Page(page) = page else {
            panic!("{page:?}");
        };
        let props: Value = from_str(&page.props).unwrap();
        props["frame"]["keys"].clone()
    };
    let turn = |w: &mut World, on: bool| {
        let body = json!({"on": on, "back": "/"});
        let answer = w.app.visit(Method::Put, "/keys", &body);
        assert!(matches!(answer, Answer::Redirect(_)), "{answer:?}");
    };
    assert_eq!(shown(&mut w), true);
    turn(&mut w, false);
    turn(&mut w, false);
    assert_eq!(shown(&mut w), false);
    w.act(BEN);
    assert_eq!(shown(&mut w), true);
    w.act(ANNA);
    turn(&mut w, true);
    assert_eq!(shown(&mut w), true);
}

#[test]
fn a_person_hears_once_that_they_were_added_and_sees_who_else_is_there() {
    let mut w = World::new();
    w.project("NEW");
    let heard = |w: &mut World| {
        let held = w.app.stand_ins();
        let added = held.notifications.iter().filter(|n| n.1.kind == "added");
        added.map(|n| n.0.clone()).collect::<Vec<_>>()
    };
    w.member("NEW", BEN, "viewer");
    assert_eq!(heard(&mut w), [[BEN.0]]);
    let held = w.read("/NEW/members");
    let share = held
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["userId"] == BEN.0);
    let change = json!({"id": share.unwrap()["id"], "role": "member"});
    w.put("/NEW/members", change);
    assert_eq!(heard(&mut w).len(), 1);

    w.act(MIA);
    w.app.put("/quiet", &json!({"kinds": ["added"]}));
    w.act(ANNA);
    w.member("NEW", MIA, "member");
    assert_eq!(heard(&mut w).len(), 1);

    w.act(BEN);
    let Answer::Page(page) = w.app.visit(Method::Get, "/NEW/summary", &json!({})) else {
        panic!("no page");
    };
    let props: Value = from_str(&page.props).unwrap();
    let crew = props["crew"].as_array().unwrap().iter();
    let mut roles: Vec<(&str, &str)> = crew
        .map(|m| (m["id"].as_str().unwrap(), m["role"].as_str().unwrap()))
        .collect();
    roles.sort_unstable();
    let mut wanted = [(ANNA.0, "admin"), (BEN.0, "member"), (MIA.0, "member")];
    wanted.sort_unstable();
    assert_eq!(roles, wanted);
}
