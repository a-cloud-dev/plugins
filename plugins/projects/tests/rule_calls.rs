use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn rule(w: &mut World, key: &str, event: &str, query: &str, actions: Value) -> i64 {
    let wanted =
        json!({"name": "Work", "event": event, "query": query, "steps": [{"actions": actions}]});
    let made = w.send(&format!("/{key}/rules"), wanted);
    made["id"].as_i64().unwrap()
}

fn labels(w: &mut World, issue: i64) -> Value {
    w.read(&format!("/issue/{issue}"))["issue"]["labels"].clone()
}

fn call(w: &mut World, rule: i64, report: &Value) {
    let body = report.to_string();
    w.app.report("rule", rule, body.as_bytes()).unwrap();
    w.app.run_jobs().unwrap();
}

fn address(w: &mut World, rule: i64) -> Option<Value> {
    let path = format!("/rules/{rule}/address");
    match w.app.visit(Method::Post, &path, &json!({})) {
        Answer::Data(found) => acloud::serde_json::from_str(&found).ok(),
        _ => None,
    }
}

#[test]
fn another_service_starts_a_rule_for_the_issues_it_names() {
    let mut w = World::new();
    w.project("CAL");
    w.project("OUT");
    let (rope, mast) = (w.issue("CAL", "Rope"), w.issue("CAL", "Mast"));
    let outside = w.issue("OUT", "Quay");
    let actions = json!([{"kind": "label", "argument": "called"},
        {"kind": "comment", "argument": "{call.who} says {call.level}{call.none}"}]);
    let id = rule(&mut w, "CAL", "called", "", actions);
    let opened = address(&mut w, id).unwrap();
    assert!(!opened["secret"].as_str().unwrap().is_empty());

    call(
        &mut w,
        id,
        &json!({"issues": ["CAL-1", "OUT-1", "CAL-99", 7], "who": "Harbour", "level": 3}),
    );
    assert_eq!(labels(&mut w, rope), json!(["called"]));
    assert_eq!(labels(&mut w, mast), json!([]));
    assert_eq!(labels(&mut w, outside), json!([]));
    let detail = w.read(&format!("/issue/{rope}"));
    assert_eq!(detail["comments"][0]["bodyText"], "Harbour says 3");
    call(&mut w, id, &json!({"who": "Harbour"}));
    assert_eq!(labels(&mut w, mast), json!([]));

    let more = json!([{"kind": "label", "argument": "all"}]);
    let all = rule(&mut w, "CAL", "called", "summary ~ Mast", more);
    call(&mut w, all, &json!({}));
    assert_eq!(labels(&mut w, mast), json!(["all"]));
}

#[test]
fn only_an_administrator_gets_the_address_of_a_rule_that_is_called() {
    let mut w = World::new();
    w.project("ADR");
    w.member("ADR", BEN, "member");
    let flag = json!([{"kind": "flag", "argument": ""}]);
    let called = rule(&mut w, "ADR", "called", "", flag.clone());
    let created = rule(&mut w, "ADR", "created", "", flag);
    assert!(address(&mut w, created).is_none());
    w.act(BEN);
    assert!(address(&mut w, called).is_none());
    w.act(ANNA);
    assert!(address(&mut w, called).is_some());
}

#[test]
fn a_rule_deletes_an_issue_and_the_log_still_names_it() {
    let mut w = World::new();
    w.project("DEL");
    let last = json!([{"kind": "delete", "argument": ""}, {"kind": "flag", "argument": ""}]);
    let wrong = json!({"name": "Work", "event": "created", "steps": [{"actions": last}]});
    assert_eq!(w.app.post("/DEL/rules", &wrong).status, 422);
    let actions = json!([{"kind": "delete", "argument": ""}]);
    let flag = json!([{"kind": "flag", "argument": ""}]);
    let wanted = json!({"name": "Clean", "event": "created", "query": "summary ~ spam",
        "steps": [{"actions": actions}, {"actions": flag}]});
    w.send("/DEL/rules", wanted);
    rule(
        &mut w,
        "DEL",
        "created",
        "",
        json!([{"kind": "label", "argument": "new"}]),
    );
    let (kept, gone) = (w.issue("DEL", "Rope"), w.issue("DEL", "spam"));
    w.app.run_jobs().unwrap();
    assert_eq!(w.app.get(&format!("/issue/{gone}")).status, 404);
    assert_eq!(labels(&mut w, kept), json!(["new"]));
    let runs = w.read("/DEL/rules/runs");
    let told: Vec<_> = runs
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            (
                run["key"].clone(),
                run["outcome"].clone(),
                run["gone"].clone(),
            )
        })
        .collect();
    assert!(
        told.contains(&(json!("DEL-2"), json!("done"), json!(true))),
        "{runs}"
    );
    assert!(
        told.contains(&(json!("DEL-1"), json!("done"), json!(false))),
        "{runs}"
    );
    assert_eq!(told.len(), 3);
}

#[test]
fn a_rule_by_the_clock_waits_for_its_hour_and_runs_once_a_day() {
    let mut w = World::new();
    w.project("HOU");
    w.issue("HOU", "Rope");
    let wanted = |hour: i32, zone: &str| {
        json!({"name": "Work", "event": "daily", "hour": hour, "zone": zone,
        "steps": [{"actions": [{"kind": "flag", "argument": ""}]}]})
    };
    for (hour, zone) in [(24, "UTC"), (8, "Harbour/Nowhere"), (8, ""), (8, "' OR 1")] {
        assert_eq!(w.app.post("/HOU/rules", &wanted(hour, zone)).status, 422);
    }
    let made = w.send("/HOU/rules", wanted(0, "Europe/Berlin"));
    assert_eq!(
        (&made["hour"], &made["zone"]),
        (&json!(0), &json!("Europe/Berlin"))
    );
    let mut runs = |yesterday: bool| {
        if yesterday {
            let text = r#"UPDATE "rule" SET "ran_on" = '2026-01-01'"#;
            w.app.run(|| acloud::db::statement(text).execute()).unwrap();
        }
        w.app.run_job("run_hourly_rules", "null").unwrap();
        w.read("/HOU/rules/runs").as_array().unwrap().len()
    };
    assert_eq!(
        [runs(false), runs(true), runs(false), runs(true)],
        [0, 1, 1, 2]
    );
}

#[test]
fn a_removed_link_a_file_and_a_move_between_projects_start_rules() {
    let mut w = World::new();
    w.project("EVE");
    w.project("NEW");
    let (one, _) = (w.issue("EVE", "Rope"), w.issue("EVE", "Mast"));
    for (key, event) in [
        ("EVE", "unlinked"),
        ("EVE", "attached"),
        ("NEW", "relocated"),
    ] {
        let actions = json!([{"kind": "label", "argument": event}]);
        rule(&mut w, key, event, "", actions);
    }
    let path = format!("/issue/{one}/links");
    w.send(&path, json!({"kind": "blocks", "issue": "EVE-2"}));
    let link = w.read(&format!("/issue/{one}"))["links"][0]["id"].clone();
    assert!(w.app.delete(&format!("/link/{link}")).status < 300);
    let file = w.app.stand_ins().attach("plan.png", "image/png", b"made");
    let path = format!("/issue/{one}/attachments");
    w.send(&path, json!({"files": [file]}));
    w.app.run_jobs().unwrap();
    assert_eq!(labels(&mut w, one), json!(["unlinked", "attached"]));
    let path = format!("/issue/{one}/project");
    w.send(&path, json!({"project": "NEW"}));
    w.app.run_jobs().unwrap();
    assert_eq!(
        labels(&mut w, one),
        json!(["unlinked", "attached", "relocated"])
    );
}
