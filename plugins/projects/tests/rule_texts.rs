use crate::common::*;
use acloud::serde_json::{Value, json};

fn told(w: &mut World, key: &str, actions: Value) -> i64 {
    let rule = json!({"name": "Tell", "event": "manual", "steps": [{"actions": actions}]});
    w.send(&format!("/{key}/rules"), rule)["id"]
        .as_i64()
        .unwrap()
}

fn start(w: &mut World, issue: i64, rule: i64) -> Value {
    let path = format!("/issue/{issue}/rules/{rule}");
    assert_eq!(w.app.post(&path, &json!({})).status, 204);
    w.app.run_jobs().unwrap();
    w.read(&format!("/issue/{issue}"))
}

fn comment(text: &str) -> Value {
    json!({"kind": "comment", "argument": text})
}

fn last(shown: &Value) -> String {
    let all = shown["comments"].as_array().unwrap();
    all.last().unwrap()["bodyText"].as_str().unwrap().to_owned()
}

fn family(w: &mut World, key: &str) -> (i64, i64) {
    w.project(key);
    let above = w.issue(key, "Say \"ahoy\" OR sink");
    let subtask = w.named(key, "types", "Subtask");
    let below = ["Rope", "Mast"].map(|name| {
        let below = json!({"typeId": subtask, "summary": name, "parentId": above});
        w.send(&format!("/{key}/issues"), below)["id"]
            .as_i64()
            .unwrap()
    });
    (above, below[0])
}

#[test]
fn a_text_counts_and_lists_issues_and_calculates_with_them() {
    let mut w = World::new();
    let (id, rope) = family(&mut w, "LOO");
    let done = w.named("LOO", "statuses", "Done");
    w.send(&format!("/issue/{rope}/move"), json!({"statusId": done}));
    let list = told(
        &mut w,
        "LOO",
        json!([comment("{issues: parent = {key} ORDER BY summary}")]),
    );
    let shown = start(&mut w, id, list);
    assert_eq!(last(&shown), "LOO-3 Mast\nLOO-2 Rope");
    let share =
        "{= {count: parent = {key} AND statusCategory = Done} / {count: parent = {key}} * 100} %";
    let share = told(&mut w, "LOO", json!([comment(share)]));
    assert_eq!(last(&start(&mut w, id, share)), "50 %");
    let same = told(
        &mut w,
        "LOO",
        json!([comment("{count: summary ~ {summary}} { kept } {nothing}")]),
    );
    assert_eq!(last(&start(&mut w, id, same)), "1 { kept } {nothing}");
}

#[test]
fn a_text_shifts_days_and_points_are_calculated() {
    let mut w = World::new();
    w.project("DAY");
    let id = w.issue("DAY", "Rope");
    let given = json!({"dueDate": "2027-02-26", "points": 3});
    let answer = w.app.patch(&format!("/issue/{id}"), &given);
    w.ok(answer);
    let rule = told(
        &mut w,
        "DAY",
        json!([comment("{due+3} {due - 1}{start+1}"), {"kind": "points", "argument": "{= {points} * 2 + 1}"}]),
    );
    let shown = start(&mut w, id, rule);
    assert_eq!(last(&shown), "2027-03-01 2027-02-25");
    assert_eq!(shown["issue"]["points"], 7.0);
    let wrong = told(&mut w, "DAY", json!([comment("{= {summary} * 2}")]));
    start(&mut w, id, wrong);
    let runs = w.read("/DAY/rules/runs");
    assert_eq!(runs[0]["outcome"], "failed");
    assert_eq!(runs[0]["detail"], "This cannot be calculated: Rope * 2");
}

#[test]
fn a_text_never_tells_of_issues_that_not_everybody_may_see() {
    let mut w = World::new();
    w.project("SEC");
    let id = w.issue("SEC", "Rope");
    w.issue("SEC", "Mast");
    let secret = w.issue("SEC", "Salary");
    w.send(
        "/SEC/config",
        json!({"action": "setSecurity", "level": {"name": "Board", "people": [ANNA.0]}}),
    );
    let level = w.named("SEC", "security", "Board");
    let answer = w
        .app
        .patch(&format!("/issue/{secret}"), &json!({"securityId": level}));
    w.ok(answer);
    let rule = told(
        &mut w,
        "SEC",
        json!([comment("{count: project = SEC}: {issues: key != {key}}")]),
    );
    assert_eq!(last(&start(&mut w, id, rule)), "2: SEC-2 Mast");
}
