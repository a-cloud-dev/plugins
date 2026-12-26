use crate::common::*;
use acloud::serde_json::{Value, json};

fn act(kind: &str, argument: Value) -> Value {
    let argument = match argument {
        Value::String(text) => text,
        other => other.to_string(),
    };
    json!({"kind": kind, "argument": argument})
}

fn rule(event: &str, actions: Value) -> Value {
    json!({"name": "Work", "event": event, "steps": [{"actions": actions}]})
}

fn setup(w: &mut World, key: &str, change: Value) {
    w.send(&format!("/{key}/config"), change);
}

fn pick(w: &mut World, issue: i64, rule: &Value) -> i32 {
    let path = format!("/issue/{issue}/rules/{rule}");
    let status = w.app.post(&path, &json!({})).status;
    w.app.run_jobs().unwrap();
    i32::from(status)
}

fn failures(w: &mut World, key: &str) -> Vec<String> {
    let runs = w.read(&format!("/{key}/rules/runs"));
    let failed = runs.as_array().unwrap().iter();
    failed
        .filter(|run| run["outcome"] == "failed")
        .map(|run| run["detail"].as_str().unwrap().to_owned())
        .collect()
}

fn furnished(key: &str) -> World {
    let mut w = World::new();
    w.project(key);
    setup(
        &mut w,
        key,
        json!({"action": "addVersion", "name": "One", "description": ""}),
    );
    setup(
        &mut w,
        key,
        json!({"action": "addComponent", "name": "Hull", "description": ""}),
    );
    setup(
        &mut w,
        key,
        json!({"action": "addField", "name": "Berth", "kind": "text", "options": []}),
    );
    w
}

#[test]
fn a_rule_fills_the_fields_of_an_issue() {
    let mut w = furnished("ACT");
    let (version, part) = (
        w.named("ACT", "versions", "One"),
        w.named("ACT", "components", "Hull"),
    );
    let (field, bug) = (
        w.named("ACT", "fields", "Berth"),
        w.named("ACT", "types", "Bug"),
    );
    let actions = json!([
        act("version", json!(version)),
        act("component", json!(part)),
        act("value", json!({"field": field, "value": "Pier 7"})),
        act("type", json!(bug)),
        act("points", json!("3.5")),
        act("start", json!("0")),
        act(
            "summary",
            json!("{type}: {summary} ({components}, {versions})")
        ),
        act("describe", json!("Priority {priority}\n{unknown} {")),
        act("watch", json!("ben")),
    ]);
    w.member("ACT", BEN, "member");
    w.send("/ACT/rules", rule("created", actions));
    let id = w.issue("ACT", "Rope {today}");
    w.app.run_jobs().unwrap();
    assert_eq!(failures(&mut w, "ACT"), Vec::<String>::new());
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["versionIds"], json!([version]));
    assert_eq!(detail["componentIds"], json!([part]));
    assert_eq!(detail["values"][field.to_string()], "Pier 7");
    assert_eq!(detail["issue"]["typeId"], bug);
    assert_eq!(detail["issue"]["points"], 3.5);
    assert!(detail["issue"]["startDate"].is_string());
    assert_eq!(detail["issue"]["summary"], "Bug: Rope {today} (Hull, One)");
    let lines = &detail["description"]["content"];
    assert_eq!(lines[0]["content"][0]["text"], "Priority Medium");
    assert_eq!(lines[1]["content"][0]["text"], "{unknown} {");
    let watchers = detail["watchers"].as_array().unwrap();
    assert!(watchers.iter().any(|one| one["id"] == "ben"));
}

#[test]
fn a_rule_makes_links_copies_and_logs() {
    let mut w = furnished("MAK");
    w.issue("MAK", "Plan");
    let bug = w.named("MAK", "types", "Bug");
    let actions = json!([
        act("link", json!({"kind": "blocks", "key": "mak-1"})),
        act(
            "create",
            json!({"typeId": bug, "summary": "Check {key}", "description": "For {reporter}", "tie": "relates"})
        ),
        act("clone", json!("")),
        act("log", json!({"minutes": 45, "note": "By {rule}"})),
        act("archive", json!("")),
    ]);
    let made = w.send("/MAK/rules", rule("manual", actions))["id"].clone();
    let id = w.issue("MAK", "Rope");
    let offered = w.read(&format!("/issue/{id}"))["rules"].clone();
    assert_eq!(offered, json!([{"id": made, "name": "Work"}]));
    assert_eq!(pick(&mut w, id, &made), 204);
    assert_eq!(failures(&mut w, "MAK"), Vec::<String>::new());
    let detail = w.read(&format!("/issue/{id}"));
    let links: Vec<(&Value, &Value)> = detail["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| (&link["kind"], &link["other"]))
        .collect();
    assert_eq!(
        links,
        [
            (&json!("blocks"), &json!("MAK-1")),
            (&json!("relates"), &json!("MAK-3")),
            (&json!("clones"), &json!("MAK-4"))
        ]
    );
    assert_eq!(detail["worklogs"][0]["minutes"], 45);
    assert_eq!(detail["worklogs"][0]["note"], "By Work");
    assert_eq!(detail["issue"]["archived"], true);
    assert_eq!(w.found("summary ~ Check"), ["MAK-3"]);
    assert_eq!(pick(&mut w, id, &made), 422);
}

#[test]
fn a_person_starts_a_rule_from_the_menu_of_an_issue() {
    let mut w = furnished("MAN");
    w.member("MAN", BEN, "member");
    w.member("MAN", MIA, "viewer");
    let actions = json!([
        act("assign", json!("initiator")),
        act("comment", json!("{initiator} takes it"))
    ]);
    let made = w.send("/MAN/rules", rule("manual", actions.clone()))["id"].clone();
    let other = w.send(
        "/MAN/rules",
        rule("created", json!([act("flag", json!(""))])),
    )["id"]
        .clone();
    let id = w.issue("MAN", "Rope");
    w.app.run_jobs().unwrap();
    w.act(MIA);
    assert_eq!(pick(&mut w, id, &made), 403);
    w.act(BEN);
    assert_eq!(pick(&mut w, id, &other), 404);
    assert_eq!(pick(&mut w, id, &made), 204);
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["issue"]["assigneeId"], "ben");
    assert_eq!(detail["comments"][0]["bodyText"], "Ben takes it");
    w.act(ANNA);
    w.project("FAR");
    let far = w.issue("FAR", "Elsewhere");
    assert_eq!(pick(&mut w, far, &made), 404);
}

#[test]
fn links_and_logged_time_start_rules() {
    let mut w = furnished("HEA");
    for (event, label) in [("linked", "tied"), ("logged", "timed")] {
        w.send(
            "/HEA/rules",
            rule(event, json!([act("label", json!(label))])),
        );
    }
    let (first, second) = (w.issue("HEA", "One"), w.issue("HEA", "Two"));
    let link = json!({"issue": "HEA-2", "kind": "blocks"});
    w.send(&format!("/issue/{first}/links"), link);
    w.send(&format!("/issue/{second}/worklogs"), json!({"minutes": 5}));
    w.app.run_jobs().unwrap();
    let mut labels = |id: i64| w.read(&format!("/issue/{id}"))["issue"]["labels"].clone();
    assert_eq!(labels(first), json!(["tied"]));
    assert_eq!(labels(second), json!(["timed"]));
}

#[test]
fn what_an_action_names_is_found_by_name_in_other_projects() {
    let mut w = furnished("AAA");
    let version = w.named("AAA", "versions", "One");
    let part = w.named("AAA", "components", "Hull");
    let other = w.project("BBB");
    setup(
        &mut w,
        "BBB",
        json!({"action": "addVersion", "name": "one", "description": ""}),
    );
    let mut shared = rule("created", json!([act("version", json!(version))]));
    shared["projects"] = json!([other]);
    w.send("/AAA/rules", shared.clone());
    shared["steps"][0]["actions"] = json!([act("component", json!(part))]);
    w.send("/AAA/rules", shared);
    let id = w.issue("BBB", "Rope");
    w.app.run_jobs().unwrap();
    let there = w.named("BBB", "versions", "one");
    assert_eq!(
        w.read(&format!("/issue/{id}"))["versionIds"],
        json!([there])
    );
    let failed = failures(&mut w, "AAA");
    assert_eq!(
        failed,
        ["What this action names does not exist in this project."]
    );
}

#[test]
fn an_action_is_checked_before_it_is_kept() {
    let mut w = furnished("CHK");
    let subtask = w.named("CHK", "types", "Subtask");
    let wrong = [
        act("version", json!("999")),
        act("component", json!("")),
        act("type", json!("0")),
        act("resolution", json!("Lost")),
        act("points", json!("many")),
        act("link", json!({"kind": "loves", "key": "CHK-1"})),
        act("link", json!({"kind": "blocks", "key": "CHK-99"})),
        act("create", json!({"typeId": subtask, "summary": "Below"})),
        act("create", json!("nothing")),
        act("log", json!({"minutes": 0})),
        act("value", json!({"field": 0, "value": "x"})),
        act("watch", json!("nobody")),
    ];
    for action in wrong {
        let answer = w.app.post("/CHK/rules", &rule("created", json!([action])));
        assert_eq!(answer.status, 422, "{action}");
    }
}

#[test]
fn a_rule_runs_on_chosen_days_and_every_hour() {
    let mut w = furnished("DAY");
    let id = w.issue("DAY", "Rope");
    let today = (acloud::Timestamp::now().unix_seconds().div_euclid(86_400) + 3).rem_euclid(7);
    let mut on = |event: &str, label: &str, days: Value| {
        let mut wanted = rule(event, json!([act("label", json!(label))]));
        wanted["days"] = days;
        w.send("/DAY/rules", wanted)["days"].clone()
    };
    assert_eq!(on("daily", "today", json!([today, today])), json!([today]));
    on("daily", "tomorrow", json!([(today + 1) % 7]));
    on("daily", "always", json!([]));
    assert_eq!(on("hourly", "hour", json!([today])), json!([]));
    let mut wrong = rule("daily", json!([act("flag", json!(""))]));
    wrong["days"] = json!([7]);
    assert_eq!(w.app.post("/DAY/rules", &wrong).status, 422);
    w.app
        .run(|| acloud::db::statement(r#"UPDATE "rule" SET "ran_on" = NULL, "hour" = 0"#).execute())
        .unwrap();
    w.app.run_job("run_hourly_rules", "null").unwrap();
    let mut labels = || w.read(&format!("/issue/{id}"))["issue"]["labels"].clone();
    assert_eq!(labels(), json!(["hour", "today", "always"]));
    w.app.run_job("run_hourly_rules", "null").unwrap();
    assert_eq!(
        w.read(&format!("/issue/{id}"))["issue"]["labels"],
        json!(["today", "always", "hour"])
    );
}

#[test]
fn a_finished_issue_gets_the_resolution_of_the_rule() {
    let mut w = furnished("RES");
    let mut wanted = rule("moved", json!([act("resolution", json!("Duplicate"))]));
    wanted["query"] = json!("statusCategory = Done");
    w.send("/RES/rules", wanted);
    let id = w.issue("RES", "Rope");
    let statuses = w.config("RES")["statuses"].clone();
    let done = statuses.as_array().unwrap().iter();
    let done = done
        .filter(|status| status["category"] == "done")
        .map(|status| status["id"].clone())
        .next()
        .unwrap();
    w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    w.app.run_jobs().unwrap();
    assert_eq!(w.read(&format!("/issue/{id}"))["resolution"], "Duplicate");
}
