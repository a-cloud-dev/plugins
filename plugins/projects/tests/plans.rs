#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use common::*;

fn plan(w: &mut World, address: &str) -> Value {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => {
            assert_eq!(screen.name, "Plans");
            let props: Value = acloud::serde_json::from_str(&screen.props).unwrap();
            props["plan"].clone()
        }
        other => panic!("not a page: {other:?}"),
    }
}

fn epic(w: &mut World, key: &str, summary: &str) -> i64 {
    let kind = w.named(key, "types", "Epic");
    let made = w.send(
        &format!("/{key}/issues"),
        json!({"typeId": kind, "summary": summary}),
    );
    made["id"].as_i64().unwrap()
}

fn summaries(rows: &Value) -> Vec<String> {
    let rows = rows.as_array().unwrap().iter();
    rows.map(|row| row["summary"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_plan_shows_epics_and_links_of_several_projects() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.project("OPS");
    let site = epic(&mut w, "WEB", "Site");
    let phone = epic(&mut w, "APP", "Phone");
    epic(&mut w, "OPS", "Quay");
    w.send(
        &format!("/issue/{site}/links"),
        json!({"issue": "APP-1", "kind": "blocks"}),
    );
    let all = plan(&mut w, "/plan");
    assert_eq!(all["projects"].as_array().unwrap().len(), 3);
    let two = plan(&mut w, "/plan?projects=WEB,APP,NONE");
    assert_eq!(summaries(&two["roadmap"]["epics"]).len(), 2);
    assert_eq!(
        two["roadmap"]["links"],
        json!([{"source": site, "target": phone}])
    );
}

#[test]
fn a_plan_never_tells_of_projects_or_issues_a_person_may_not_see() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.member("WEB", BEN, "member");
    epic(&mut w, "WEB", "Open to Ben");
    epic(&mut w, "APP", "Hidden project");
    let secret = epic(&mut w, "WEB", "Hidden issue");
    let level = json!({"action": "setSecurity", "level": {"name": "Admins", "least": 3, "people": [], "standard": false}});
    assert_eq!(w.app.post("/WEB/config", &level).status, 200);
    let id = w.config("WEB")["security"][0]["id"].clone();
    let patched = w
        .app
        .patch(&format!("/issue/{secret}"), &json!({"securityId": id}));
    assert_eq!(patched.status, 200);
    w.act(BEN);
    let seen = plan(&mut w, "/plan?projects=WEB,APP");
    assert_eq!(summaries(&seen["roadmap"]["epics"]), ["Open to Ben"]);
    assert_eq!(seen["projects"].as_array().unwrap().len(), 1);
}

#[test]
fn capacity_counts_points_against_what_the_team_can_do() {
    let mut w = World::new();
    w.project("RUN");
    let sprint = w.send("/RUN/sprints", json!({}))["id"].as_i64().unwrap();
    let one = w.issue("RUN", "Sized");
    let two = w.issue("RUN", "Not sized");
    for id in [one, two] {
        let points = if id == one { json!(8) } else { Value::Null };
        let body = json!({"points": points, "assigneeId": ANNA.0});
        assert_eq!(w.app.patch(&format!("/issue/{id}"), &body).status, 200);
        w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
    }
    w.send(
        &format!("/sprint/{sprint}/start"),
        json!({"startsAt": 1_800_000_000, "endsAt": 1_801_000_000}),
    );
    let seen = plan(&mut w, "/plan");
    let load = &seen["sprints"][0];
    assert_eq!(load["points"], 8.0);
    assert_eq!(load["unsizedIssues"], 1);
    assert_eq!(load["usual"], Value::Null);
    let person = &seen["people"][0];
    assert_eq!(
        (&person["points"], &person["issues"]),
        (&json!(8.0), &json!(2))
    );
}

#[test]
fn tried_dates_are_applied_together_or_not_at_all() {
    let mut w = World::new();
    w.project("WEB");
    let one = epic(&mut w, "WEB", "One");
    let two = epic(&mut w, "WEB", "Two");
    let shift = |id: i64, start: &str, end: &str| json!({"id": id, "start": start, "end": end});
    let body = json!({"shifts": [shift(one, "2027-01-04", "2027-01-20"), shift(two, "2027-02-01", "2027-02-20")], "back": "/plan"});
    let answer = w.app.visit(Method::Post, "/plan", &body);
    assert!(matches!(answer, Answer::Redirect(_)), "{answer:?}");
    let seen = w.read(&format!("/issue/{two}"));
    assert_eq!(seen["issue"]["dueDate"], "2027-02-20");
    let bars = plan(&mut w, "/plan")["roadmap"]["epics"].clone();
    assert_eq!(bars[0]["startDate"], "2027-01-04");
    assert_eq!(bars[1]["dueDate"], "2027-02-20");
    w.member("WEB", BEN, "viewer");
    w.act(BEN);
    let answer = w.app.visit(Method::Post, "/plan", &body);
    assert!(!matches!(answer, Answer::Redirect(_)), "{answer:?}");
}
