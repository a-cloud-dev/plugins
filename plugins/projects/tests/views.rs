use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const FAR: i64 = 4_000_000_000;

fn page(w: &mut World, address: &str) -> Value {
    match w.app.visit(Method::Get, address, &json!({})) {
        Answer::Page(screen) => acloud::serde_json::from_str(&screen.props).unwrap(),
        other => panic!("not a page: {other:?}"),
    }
}

fn dated(w: &mut World, id: i64, start: Option<&str>, due: Option<&str>) {
    let dates = json!({"startDate": start, "dueDate": due});
    let response = w.app.patch(&format!("/issue/{id}"), &dates);
    w.ok(response);
}

fn sprints(w: &mut World, body: &Value) -> bool {
    let sent = json!({"sprint": body, "back": "/WEB/backlog"});
    let answer = w.app.visit(Method::Post, "/WEB/sprints", &sent);
    matches!(answer, Answer::Redirect(_))
}

fn sprint_of(w: &mut World, issue: i64) -> Value {
    w.read(&format!("/issue/{issue}"))["issue"]["sprintId"].clone()
}

#[test]
fn the_calendar_shows_what_touches_its_days_and_counts_the_rest() {
    let mut w = World::new();
    w.project("WEB");
    let ids: Vec<i64> = ["Due", "Long", "Later", "Open"]
        .iter()
        .map(|name| w.issue("WEB", name))
        .collect();
    dated(&mut w, ids[0], None, Some("2026-03-18"));
    dated(&mut w, ids[1], Some("2026-02-01"), Some("2026-04-20"));
    dated(&mut w, ids[2], None, Some("2026-05-20"));
    let soon = "due >= 0d AND due <= 100000d";
    assert_eq!(w.found(soon), w.found("due >= startOfDay()"));
    assert_eq!(w.found("due < 0d"), w.found("due < startOfDay()"));
    for wrong in ["d", "--3d", "3x"] {
        let query = encoded(&format!("due > \"{wrong}\""));
        assert_eq!(w.get(&format!("/search?q={query}")).status, 422);
    }
    let month = page(&mut w, "/WEB/calendar?day=2026-03-05")["calendar"].clone();
    assert_eq!(keys(&month["issues"]), ["WEB-2", "WEB-1"]);
    assert_eq!(month["view"], "month");
    assert_eq!(month["undatedTotal"], 1);
    assert_eq!(month["undated"], json!([]));
    let week = page(&mut w, "/WEB/calendar?view=week&day=2026-05-20")["calendar"].clone();
    assert_eq!(keys(&week["issues"]), ["WEB-3"]);
    assert_eq!(keys(&week["undated"]), ["WEB-4"]);
    w.act(BEN);
    for path in ["/WEB/calendar", "/WEB/summary"] {
        assert_eq!(w.app.visit(Method::Get, path, &json!({})), Answer::NotFound);
    }
}

fn sum_of(overview: &Value, field: &str) -> i64 {
    let cells = overview["cells"].as_array().unwrap().iter();
    cells.map(|cell| cell[field].as_i64().unwrap()).sum()
}

#[test]
fn the_summary_counts_the_week_and_every_status_type_and_person() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let one = w.issue("WEB", "One");
    let two = w.issue("WEB", "Two");
    let done = w.named("WEB", "statuses", "Done");
    w.send(&format!("/issue/{one}/move"), json!({"statusId": done}));
    let add = json!({"action": "addComponent", "name": "Pier"});
    w.send("/WEB/config", add);
    let pier = w.named("WEB", "components", "Pier");
    for patch in [
        json!({"componentIds": [pier]}),
        json!({"assigneeId": "ben"}),
    ] {
        let response = w.app.patch(&format!("/issue/{two}"), &patch);
        w.ok(response);
    }
    let shown = page(&mut w, "/WEB/summary")["overview"].clone();
    assert_eq!(
        shown["components"],
        json!([{"name": "Pier", "lead": null, "open": 1, "total": 1}])
    );
    let sums = ["completed", "updated", "created", "due"].map(|field| sum_of(&shown, field));
    assert_eq!(sums, [1, 2, 2, 0]);
    let cells = shown["cells"].as_array().unwrap();
    let count = |fits: &dyn Fn(&Value) -> bool| -> i64 {
        let fitting = cells.iter().filter(|cell| fits(cell));
        fitting.map(|cell| cell["count"].as_i64().unwrap()).sum()
    };
    assert_eq!(count(&|cell| cell["status"] == done), 1);
    assert_eq!(count(&|cell| cell["name"] == "Ben"), 1);
    assert_eq!(shown["changes"][0]["key"], "WEB-2");
    assert_eq!(shown["changes"][0]["change"]["newValue"], "Ben");
}

#[test]
fn a_reopened_sprint_gets_back_what_was_open_except_from_a_running_one() {
    let mut w = World::new();
    w.project("WEB");
    let ids: Vec<i64> = ["Done", "Back", "Taken"]
        .iter()
        .map(|name| w.issue("WEB", name))
        .collect();
    let first = w.send("/WEB/sprints", json!({}))["id"].as_i64().unwrap();
    w.send("/issue/bulk", json!({"ids": ids, "sprintId": first}));
    let start = json!({"goal": "", "startsAt": 1_000_000, "endsAt": 2_209_600});
    w.send(&format!("/sprint/{first}/start"), start.clone());
    let done = w.named("WEB", "statuses", "Done");
    w.send(
        &format!("/issue/{}/move", ids[0]),
        json!({"statusId": done}),
    );
    let again = json!({"op": "reopen", "id": first, "endsAt": FAR});
    assert!(!sprints(&mut w, &again), "a running sprint is not reopened");
    let into_new = json!({"op": "complete", "id": first, "intoNew": true});
    assert!(sprints(&mut w, &into_new));
    let next = sprint_of(&mut w, ids[1]).as_i64().unwrap();
    assert_ne!(next, first);
    let other = w.send("/WEB/sprints", json!({}))["id"].as_i64().unwrap();
    w.send(
        &format!("/issue/{}/move", ids[2]),
        json!({"sprintId": other}),
    );
    w.send(&format!("/sprint/{other}/start"), start);
    w.member("WEB", BEN, "member");
    w.act(BEN);
    assert!(!sprints(&mut w, &again), "a member may not reopen");
    w.act(ANNA);
    let early = json!({"op": "reopen", "id": first, "endsAt": 5});
    assert!(!sprints(&mut w, &early));
    assert!(sprints(&mut w, &again));
    assert_eq!(sprint_of(&mut w, ids[0]), first);
    assert_eq!(sprint_of(&mut w, ids[1]), first);
    assert_eq!(sprint_of(&mut w, ids[2]), other);
    let report = w.read(&format!("/WEB/reports?sprint={first}"));
    assert_eq!(report["sprint"]["state"], "active");
    assert_eq!(report["sprint"]["endsAt"], FAR);
}

#[test]
fn many_issues_change_type_and_project_lose_a_label_and_are_watched() {
    let mut w = World::new();
    w.project("WEB");
    w.project("APP");
    w.member("WEB", BEN, "member");
    let ids = [w.issue("WEB", "One"), w.issue("WEB", "Two")];
    w.send("/issue/bulk", json!({"ids": ids, "addLabel": "ports"}));
    w.send("/issue/bulk", json!({"ids": ids, "addLabel": "docks"}));
    w.send("/issue/bulk", json!({"ids": ids, "removeLabel": "ports"}));
    assert!(w.found("labels = ports").is_empty());
    assert_eq!(w.found("labels = docks").len(), 2);
    let bug = w.named("WEB", "types", "Bug");
    w.send("/issue/bulk", json!({"ids": ids, "patch": {"typeId": bug}}));
    assert_eq!(w.found("type = Bug").len(), 2);
    w.act(BEN);
    let away = json!({"ids": ids, "project": "APP"});
    assert_eq!(w.send("/issue/bulk", away.clone())["failed"], 2);
    w.send("/issue/bulk", json!({"ids": ids, "watch": true}));
    assert_eq!(w.found("watcher = currentUser()").len(), 2);
    w.send("/issue/bulk", json!({"ids": ids, "watch": false}));
    assert!(w.found("watcher = currentUser()").is_empty());
    w.act(ANNA);
    assert_eq!(w.send("/issue/bulk", away)["changed"], 2);
    let mut there = w.found("project = APP");
    there.sort();
    assert_eq!(there, ["APP-1", "APP-2"]);
}

#[test]
fn the_examples_tell_one_history_on_every_screen() {
    let mut w = World::new();
    let body = json!({"key": "DEMO", "name": "Demo", "kind": "scrum", "examples": true});
    w.send("/", body);
    let summary = page(&mut w, "/DEMO/summary")["overview"].clone();
    let created = sum_of(&summary, "created");
    let times: Vec<Option<i64>> = summary["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["change"]["at"].as_i64())
        .collect();
    assert!(times.is_sorted_by(|newer, older| newer >= older));
    let since = 7 * 86_400;
    let told = |field: &str| {
        let changes = summary["changes"].as_array().unwrap().clone();
        let newest = changes[0]["change"]["at"].as_i64().unwrap();
        changes
            .iter()
            .filter(|entry| entry["change"]["field"] == field)
            .filter(|entry| newest + 86_400 - entry["change"]["at"].as_i64().unwrap() <= since)
            .count() as i64
    };
    assert_eq!((created, told("created")), (5, 5));
    let opened = w.read("/DEMO/issues/DEMO-3");
    let first = opened["activity"].as_array().unwrap().last().unwrap();
    assert_eq!(first["at"], opened["issue"]["createdAt"]);
    assert_eq!(opened["sprintName"], "DEMO Sprint 1");
}

#[test]
fn the_summary_counts_only_issues_with_a_chosen_label() {
    let mut w = World::new();
    w.project("WEB");
    for (title, label) in [("One", "ui"), ("Two", "sound"), ("Three", "")] {
        let id = w.issue("WEB", title);
        let labels: Vec<&str> = Some(label)
            .filter(|word| !word.is_empty())
            .into_iter()
            .collect();
        let response = w
            .app
            .patch(&format!("/issue/{id}"), &json!({"labels": labels}));
        w.ok(response);
    }
    for (chosen, count) in [("", 3), ("ui", 1), ("ui%20sound", 2), ("none", 0)] {
        let address = format!("/WEB/summary?labels={chosen}");
        let shown = page(&mut w, &address)["overview"].clone();
        assert_eq!(sum_of(&shown, "count"), count, "{chosen}");
        assert_eq!(shown["labels"], json!(["sound", "ui"]));
        let changed = shown["changes"].as_array().unwrap();
        assert_eq!(changed.is_empty(), count == 0);
    }
}

#[test]
fn the_search_over_all_projects_shows_an_issue_beside_and_creating_tells_the_id() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    let kind = w.named("OPS", "types", "Task");
    let sent = json!({"issue": {"typeId": kind, "summary": "Oil the crane"}});
    let Answer::Data(made) = w.app.visit(Method::Post, "/OPS/issues", &sent) else {
        panic!("no data");
    };
    let made: Value = acloud::serde_json::from_str(&made).unwrap();
    assert_eq!(made["key"], "OPS-1");
    let shown = page(&mut w, "/search?issue=OPS-1");
    assert_eq!(shown["panel"]["detail"]["issue"]["id"], made["id"]);
    assert_eq!(shown["panel"]["project"]["key"], "OPS");
    assert!(page(&mut w, "/search")["panel"].is_null());
}
