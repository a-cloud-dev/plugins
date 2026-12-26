use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn act(kind: &str, argument: &str) -> Value {
    json!({"kind": kind, "argument": argument})
}

fn labels(w: &mut World, id: i64) -> Value {
    w.read(&format!("/issue/{id}"))["issue"]["labels"].clone()
}

fn patch(w: &mut World, id: i64, change: Value) {
    let answer = w.app.patch(&format!("/issue/{id}"), &change);
    w.ok(answer);
}

#[test]
fn a_rule_has_a_condition_an_otherwise_and_a_log() {
    let mut w = World::new();
    w.project("AUT");
    let rule = json!({"name": "Sort", "event": "edited", "field": "priority", "query": "type = Task",
    "steps": [
        {"query": "priority = Highest", "actions": [act("label", "urgent"), act("comment", "{key} is urgent: {summary}")]},
        {"otherwise": true, "actions": [act("unlabel", "urgent")]}
    ]});
    let rule = w.send("/AUT/rules", rule);
    w.member("AUT", BEN, "member");
    let id = w.issue("AUT", "Broken rope");
    w.act(BEN);
    w.put(&format!("/issue/{id}/watch"), json!({"watching": true}));
    w.act(ANNA);
    patch(&mut w, id, json!({"summary": "Torn rope"}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read("/AUT/rules/runs"), json!([]));
    patch(&mut w, id, json!({"priority": 5}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, id), json!(["urgent"]));
    let told = w.app.stand_ins().notifications.last().unwrap().clone();
    assert_eq!(
        (told.0, told.1.kind.as_str()),
        (vec!["ben".to_owned()], "changed_by_rule")
    );
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(
        detail["comments"][0]["bodyText"],
        "AUT-1 is urgent: Torn rope"
    );
    patch(&mut w, id, json!({"priority": 2}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, id), json!([]));
    let runs = w.read("/AUT/rules/runs");
    let found: Vec<(&Value, &Value)> = runs
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (&r["outcome"], &r["detail"]))
        .collect();
    assert_eq!(
        found,
        [
            (&json!("done"), &json!("unlabel")),
            (&json!("done"), &json!("label,comment"))
        ]
    );

    let mut off = rule.clone();
    off["enabled"] = json!(false);
    w.put(&format!("/rules/{}", rule["id"]), off);
    patch(&mut w, id, json!({"priority": 5}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, id), json!([]));
    w.act(MIA);
    assert_eq!(w.get("/AUT/rules/runs").status, 404);
}

#[test]
fn nobody_is_told_of_what_a_rule_did_after_their_own_change() {
    let mut w = World::new();
    w.project("OWN");
    let rule = json!({"name": "Sort", "event": "edited", "field": "priority",
    "steps": [{"actions": [act("label", "urgent")]}]});
    w.send("/OWN/rules", rule);
    w.member("OWN", BEN, "member");
    let id = w.issue("OWN", "Broken rope");
    w.act(BEN);
    w.put(&format!("/issue/{id}/watch"), json!({"watching": true}));
    patch(&mut w, id, json!({"priority": 5}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, id), json!(["urgent"]));
    let told = &w.app.stand_ins().notifications;
    let by_rule = told.iter().filter(|(_, n)| n.kind == "changed_by_rule");
    let people: Vec<&Vec<String>> = by_rule.map(|(to, _)| to).collect();
    assert_eq!(people, [&vec!["anna".to_owned()]]);
}

#[test]
fn a_branch_reaches_the_parent_and_the_subtasks() {
    let mut w = World::new();
    w.project("AUT");
    let done = w.named("AUT", "statuses", "Done");
    let started = w.named("AUT", "statuses", "In Progress");
    let subtask = w.named("AUT", "types", "Subtask");
    w.send("/AUT/rules", json!({"name": "Start above", "event": "moved", "toStatusId": started,
        "steps": [{"scope": "parent", "query": "status = \"To Do\"", "actions": [act("move", &started.to_string())]}]}));
    w.send("/AUT/rules", json!({"name": "Close below", "event": "moved", "toStatusId": done,
        "steps": [{"scope": "children", "query": "statusCategory != Done", "actions": [act("move", &done.to_string())]}]}));
    w.send("/AUT/rules", json!({"name": "Check list", "event": "created", "query": "type = Task",
        "steps": [{"actions": [act("subtask", "Check {summary}"), act("flag", ""), act("due", "3")]}]}));
    let id = w.issue("AUT", "Moor the ship");
    w.app.run_jobs().unwrap();
    let child = w.read("/AUT/issues/AUT-2")["issue"].clone();
    assert_eq!(
        (&child["summary"], &child["typeId"], &child["parentId"]),
        (&json!("Check Moor the ship"), &json!(subtask), &json!(id))
    );
    assert_eq!(
        w.found("flagged is not empty AND due is not empty"),
        ["AUT-1"]
    );
    w.send(
        &format!("/issue/{}/move", child["id"]),
        json!({"statusId": started}),
    );
    w.app.run_jobs().unwrap();
    assert_eq!(
        w.found("status = \"In Progress\" ORDER BY key"),
        ["AUT-1", "AUT-2"]
    );
    w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.found("status = Done ORDER BY key"), ["AUT-1", "AUT-2"]);
}

#[test]
fn a_failing_rule_is_logged_and_a_condition_sees_only_its_project() {
    let mut w = World::new();
    w.project("AUT");
    w.project("OTH");
    w.issue("OTH", "Elsewhere");
    let rule = |query: &str, step: Value| json!({"name": "R", "event": "commented", "query": query, "steps": [step]});
    let into = json!({"actions": [act("sprint", "")]});
    for query in ["status = = Done", "key = OTH-1 ORDER BY key", "a) OR (b"] {
        assert_eq!(
            w.app.post("/AUT/rules", &rule(query, into.clone())).status,
            422,
            "{query}"
        );
    }
    let outside = json!({"actions": [act("assign", "ben")]});
    assert_eq!(w.app.post("/AUT/rules", &rule("", outside)).status, 422);
    let first = json!({"otherwise": true, "actions": [act("flag", "")]});
    assert_eq!(w.app.post("/AUT/rules", &rule("", first)).status, 422);
    let never = json!({"name": "N", "event": "created", "steps": [into.clone(), {"otherwise": true, "actions": [act("flag", "")]}]});
    assert_eq!(w.app.post("/AUT/rules", &never).status, 422);
    w.send("/AUT/rules", rule("", into));
    let id = w.issue("AUT", "No sprint here");
    let body = json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": "hello"}]}]});
    w.send(&format!("/issue/{id}/comments"), json!({"body": body}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read("/AUT/rules/runs")[0]["outcome"], "failed");
}

#[test]
fn rules_hear_of_sprints_and_releases() {
    let mut w = World::new();
    w.send("/", json!({"key": "SPR", "name": "SPR", "kind": "scrum"}));
    for event in ["sprintStarted", "sprintCompleted", "released"] {
        let steps = json!([{"actions": [act("label", event)]}]);
        w.send(
            "/SPR/rules",
            json!({"name": event, "event": event, "query": "", "steps": steps}),
        );
    }
    let (inside, outside) = (w.issue("SPR", "Inside"), w.issue("SPR", "Outside"));
    let sprint = w.send("/SPR/sprints", json!({}))["id"].as_i64().unwrap();
    patch(&mut w, inside, json!({"points": 2}));
    w.send(
        &format!("/issue/{inside}/move"),
        json!({"sprintId": sprint}),
    );
    let start = json!({"goal": "", "startsAt": 1_000_000, "endsAt": 4_000_000_000_i64});
    w.send(&format!("/sprint/{sprint}/start"), start);
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, inside), json!(["sprintStarted"]));
    w.send(&format!("/sprint/{sprint}/complete"), json!({}));
    w.app.run_jobs().unwrap();
    assert_eq!(
        labels(&mut w, inside),
        json!(["sprintStarted", "sprintCompleted"])
    );
    let version = json!({"action": "addVersion", "name": "One", "description": ""});
    w.send("/SPR/config", version);
    let version = w.named("SPR", "versions", "One");
    patch(&mut w, inside, json!({"versionIds": [version]}));
    for released in [true, false] {
        let change = json!({"action": "releaseVersion", "id": version, "released": released});
        w.send("/SPR/config", change);
    }
    w.app.run_jobs().unwrap();
    let runs = w.read("/SPR/rules/runs");
    assert_eq!(runs.as_array().unwrap().len(), 3);
    assert_eq!(runs[0]["detail"], "label");
    assert_eq!(labels(&mut w, outside), json!([]));
}

#[test]
fn a_rule_knows_people_by_name_although_nobody_is_signed_in() {
    let mut w = World::new();
    w.project("NAM");
    w.member("NAM", BEN, "member");
    w.send(
        "/NAM/rules",
        json!({"name": "Thanks", "event": "edited", "field": "assignee", "query": "assignee = Ben",
        "steps": [{"actions": [act("comment", "@Anna {assignee} takes {key}")]}]}),
    );
    let id = w.issue("NAM", "Broken rope");
    patch(&mut w, id, json!({"assigneeId": "ben"}));
    w.app.run_jobs().unwrap();
    let runs = w.read("/NAM/rules/runs");
    assert_eq!(runs[0]["outcome"], "done", "{runs}");
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["comments"][0]["bodyText"], "@Anna Ben takes NAM-1");
}

#[test]
fn a_daily_rule_can_be_counted_and_run_now() {
    let mut w = World::new();
    w.project("NOW");
    let (late, calm) = (w.issue("NOW", "Late"), w.issue("NOW", "Calm"));
    patch(&mut w, late, json!({"dueDate": "2020-01-01"}));
    let rule = |event: &str, enabled: bool| json!({"name": "Late", "event": event, "enabled": enabled, "query": "due < startOfDay()", "steps": [{"actions": [act("label", "late")]}]});
    let daily = w.send("/NOW/rules", rule("daily", true))["id"].clone();
    let created = w.send("/NOW/rules", rule("created", true))["id"].clone();
    let off = w.send("/NOW/rules", rule("daily", false))["id"].clone();
    for refused in [created, off] {
        let path = format!("/rules/{refused}/run");
        assert_eq!(w.app.post(&path, &json!({})).status, 422);
    }
    let answer = w.app.post(&format!("/rules/{daily}/run"), &json!({}));
    w.ok(answer);
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, late), json!(["late"]));
    assert_eq!(labels(&mut w, calm), json!([]));
    let count = |w: &mut World, query: &str| {
        let path = format!("/NOW/fitting?q={query}");
        w.app.visit(Method::Get, &path, &json!({}))
    };
    assert!(
        matches!(count(&mut w, "due%20%3C%20startOfDay()"), Answer::Data(found) if found == r#"{"total":1}"#)
    );
    w.member("NOW", BEN, "member");
    w.act(BEN);
    assert!(!matches!(count(&mut w, ""), Answer::Data(_)));
    assert_eq!(
        w.app
            .post(&format!("/rules/{daily}/run"), &json!({}))
            .status,
        403
    );
}

#[test]
fn a_rule_hears_several_events_and_each_keeps_its_own_limit() {
    let mut w = World::new();
    w.project("SEV");
    let doing = w.named("SEV", "statuses", "In Progress");
    let id = w.issue("SEV", "Rope");
    let steps = json!([{"actions": [act("comment", "{status}")]}]);
    let mut wanted = json!({"name": "Both", "event": "moved", "also": ["edited", "moved"],
        "toStatusId": doing, "field": "priority", "query": "", "steps": steps});
    let made = w.send("/SEV/rules", wanted.clone());
    assert_eq!(made["also"], json!(["edited"]));
    patch(&mut w, id, json!({"summary": "Torn rope"}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read("/SEV/rules/runs"), json!([]));
    patch(&mut w, id, json!({"priority": 5}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read("/SEV/rules/runs").as_array().unwrap().len(), 1);
    w.send(&format!("/issue/{id}/move"), json!({"statusId": doing}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read("/SEV/rules/runs").as_array().unwrap().len(), 2);
    for (event, also) in [("daily", "moved"), ("moved", "daily"), ("moved", "manual")] {
        wanted["event"] = json!(event);
        wanted["also"] = json!([also]);
        assert_eq!(
            w.app.post("/SEV/rules", &wanted).status,
            422,
            "{event} {also}"
        );
    }
}
