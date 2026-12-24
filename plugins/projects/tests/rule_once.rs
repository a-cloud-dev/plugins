use crate::common::*;
use acloud::fetch::Body;
use acloud::serde_json::{Value, json};

const SERVER: &str = "hooks.example.org";

fn act(kind: &str, argument: &str) -> Value {
    json!({"kind": kind, "argument": argument})
}

fn rule(event: &str, query: &str, actions: Value) -> Value {
    json!({"name": "Harbour round", "event": event, "query": query,
        "steps": [{"scope": "once", "actions": actions}]})
}

fn making(w: &mut World, key: &str, summary: &str) -> Value {
    let kind = w.named(key, "types", "Task");
    let text = json!({"typeId": kind, "summary": summary, "description": "", "tie": ""});
    act("create", &text.to_string())
}

fn summaries(w: &mut World, key: &str) -> Vec<String> {
    let listed = w.read(&format!("/{key}/backlog"));
    let issues = listed["issues"].as_array().unwrap().iter();
    issues
        .map(|one| one["summary"].as_str().unwrap().to_owned())
        .collect()
}

fn run(w: &mut World, rule: &Value) {
    w.send(&format!("/rules/{}/run", rule["id"]), json!({}));
    w.app.run_jobs().unwrap();
}

#[test]
fn a_rule_by_the_clock_creates_one_issue_however_many_there_are() {
    let mut w = World::new();
    w.project("ONE");
    w.issue("ONE", "Rope");
    w.issue("ONE", "Mast");
    let made = making(&mut w, "ONE", "Round {project}: {count: summary ~ Rope}");
    let kept = w.send("/ONE/rules", rule("daily", "", json!([made])));
    run(&mut w, &kept);
    let name = w.read("/ONE")["name"].as_str().unwrap().to_owned();
    let mut found = summaries(&mut w, "ONE");
    found.sort();
    let mut wanted = vec![
        "Mast".to_owned(),
        "Rope".to_owned(),
        format!("Round {name}: 1"),
    ];
    wanted.sort();
    assert_eq!(found, wanted);
    let runs = w.read("/ONE/rules/runs");
    assert_eq!(runs.as_array().unwrap().len(), 1);
    assert_eq!(runs[0]["detail"], "create");
    assert_eq!(runs[0]["gone"], json!(true));
}

#[test]
fn a_condition_decides_whether_it_runs_at_all() {
    let mut w = World::new();
    w.project("TWO");
    let made = making(&mut w, "TWO", "Look at the ropes");
    let wanted = rule("daily", "summary ~ Rope", json!([made]));
    let kept = w.send("/TWO/rules", wanted);
    run(&mut w, &kept);
    assert!(summaries(&mut w, "TWO").is_empty());
    assert_eq!(w.read("/TWO/rules/runs")[0]["outcome"], "none");
    w.issue("TWO", "Rope");
    run(&mut w, &kept);
    assert_eq!(summaries(&mut w, "TWO").len(), 2);
}

#[test]
fn a_released_version_is_told_once_and_not_for_each_issue() {
    let mut w = World::new();
    w.project("REL");
    w.member("REL", BEN, "member");
    w.app.stand_ins().server("requests", SERVER, 443);
    w.app
        .stand_ins()
        .answer("https://hooks.example.org/", 200, "{}");
    let call = json!({"to": SERVER, "method": "POST", "path": "/out/{version}", "body": ""});
    let actions = json!([act("web", &call.to_string()), act("notify", "ben")]);
    w.send("/REL/rules", rule("released", "", actions));
    w.send(
        "/REL/config",
        json!({"action": "addVersion", "name": "Spring", "description": "Calm"}),
    );
    let version = w.named("REL", "versions", "Spring");
    for summary in ["Rope", "Mast"] {
        let id = w.issue("REL", summary);
        let given = w
            .app
            .patch(&format!("/issue/{id}"), &json!({"versionIds": [version]}));
        w.ok(given);
    }
    w.app.run_jobs().unwrap();
    let before = w.app.stand_ins().notifications.len();
    w.send(
        "/REL/config",
        json!({"action": "releaseVersion", "id": version, "released": true}),
    );
    w.app.run_jobs().unwrap();
    let held = w.app.stand_ins();
    assert_eq!(held.requests.len(), 1);
    assert_eq!(held.requests[0].url, "https://hooks.example.org/out/Spring");
    let Body::Bytes(bytes) = &held.requests[0].body else {
        panic!("a body");
    };
    let sent: Value = acloud::serde_json::from_slice(bytes).unwrap();
    assert_eq!(sent["about"], json!({"version": "Spring", "goal": "Calm"}));
    assert_eq!(sent["project"], "REL");
    let told: Vec<_> = held.notifications[before..].iter().collect();
    let once: Vec<_> = told.iter().filter(|(_, n)| n.kind == "rule_once").collect();
    assert_eq!(once.len(), 1);
    assert_eq!(once[0].0, ["ben"]);
}

#[test]
fn a_new_sprint_and_a_new_version_start_a_rule() {
    let mut w = World::new();
    w.project("NEW");
    let sprint = making(&mut w, "NEW", "Prepare {sprint}");
    let version = making(&mut w, "NEW", "Announce {version}");
    w.send("/NEW/rules", rule("sprintCreated", "", json!([sprint])));
    w.send("/NEW/rules", rule("versionCreated", "", json!([version])));
    w.send("/NEW/sprints", json!({"name": "Calm sea"}));
    w.send(
        "/NEW/config",
        json!({"action": "addVersion", "name": "Spring", "description": ""}),
    );
    w.app.run_jobs().unwrap();
    let mut found = summaries(&mut w, "NEW");
    found.sort();
    assert_eq!(found, ["Announce Spring", "Prepare Calm sea"]);
}

#[test]
fn a_call_without_issues_runs_once_with_its_values() {
    let mut w = World::new();
    w.project("CAL");
    w.issue("CAL", "Rope");
    let made = making(&mut w, "CAL", "{call.level}: storm");
    let kept = w.send("/CAL/rules", rule("called", "", json!([made])));
    let id = kept["id"].as_i64().unwrap();
    let path = format!("/rules/{id}/address");
    w.app.visit(acloud::http::Method::Post, &path, &json!({}));
    let body = json!({"level": 3}).to_string();
    w.app.report("rule", id, body.as_bytes()).unwrap();
    w.app.run_jobs().unwrap();
    let found = summaries(&mut w, "CAL");
    assert_eq!(found.iter().filter(|one| *one == "3: storm").count(), 1);
    assert_eq!(found.len(), 2);
}

#[test]
fn what_needs_an_issue_is_refused_for_a_step_that_runs_once() {
    let mut w = World::new();
    w.project("BAD");
    let label = json!([act("label", "calm")]);
    let assignee = json!([act("notify", "assignee")]);
    let ben = json!([act("notify", "ben")]);
    for wanted in [
        rule("daily", "", label.clone()),
        rule("daily", "", assignee),
        rule("created", "", ben.clone()),
        json!({"name": "A", "event": "sprintCreated", "query": "", "steps": [{"actions": label}]}),
        json!({"name": "A", "event": "daily", "query": "",
            "steps": [{"scope": "once", "query": "type = Bug", "actions": ben}]}),
    ] {
        assert_eq!(w.app.post("/BAD/rules", &wanted).status, 422, "{wanted}");
    }
}

#[test]
fn a_rule_for_several_projects_hears_a_sprint_in_each_of_them() {
    let mut w = World::new();
    w.project("HOM");
    let far = w.project("FAR");
    let made = making(&mut w, "HOM", "Prepare {sprint}");
    let mut wanted = rule("sprintStarted", "", json!([made]));
    wanted["projects"] = json!([far]);
    w.send("/HOM/rules", wanted);
    let id = w.issue("FAR", "Rope");
    let sprint = w.send("/FAR/sprints", json!({"name": "Swell"}))["id"].clone();
    w.send(&format!("/issue/{id}/move"), json!({"sprintId": sprint}));
    let start = json!({"goal": "", "startsAt": 1_000_000, "endsAt": 4_000_000_000_i64});
    w.send(&format!("/sprint/{sprint}/start"), start);
    w.app.run_jobs().unwrap();
    assert!(summaries(&mut w, "HOM").is_empty());
    assert!(
        w.found("project = FAR AND summary ~ \"Prepare Swell\"")
            .len()
            == 1
    );
}
