use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const DAY: i64 = 86_400;
const FRIDAY: i64 = 1_798_761_600 - 7 * DAY;

fn ideal(w: &mut World, sprint: i64) -> Vec<f64> {
    let report = w.read(&format!("/WEB/reports?sprint={sprint}"));
    let points = report["burndown"].as_array().unwrap().clone();
    points
        .iter()
        .map(|point| point["ideal"].as_f64().unwrap())
        .collect()
}

fn days_off(w: &mut World, days: &Value) -> bool {
    let sent = json!({"project": {"daysOff": days}, "back": "/WEB/settings"});
    let answer = w.app.visit(Method::Put, "/projects/WEB", &sent);
    matches!(answer, Answer::Redirect(_))
}

#[test]
fn the_ideal_line_rests_on_days_off() {
    let mut w = World::new();
    w.project("WEB");
    let issue = w.issue("WEB", "Work");
    let points = w
        .app
        .patch(&format!("/issue/{issue}"), &json!({"points": 4}));
    w.ok(points);
    let sprint = w.send("/WEB/sprints", json!({}))["id"].as_i64().unwrap();
    w.send(&format!("/issue/{issue}/move"), json!({"sprintId": sprint}));
    let span = json!({"startsAt": FRIDAY, "endsAt": FRIDAY + 5 * DAY});
    w.send(&format!("/sprint/{sprint}/start"), span);
    let plain = ideal(&mut w, sprint);
    assert_eq!(plain[..2], [4.0, 3.2]);

    assert!(days_off(&mut w, &json!({"weekdays": [6, 5]})));
    let rested = ideal(&mut w, sprint);
    assert_eq!(rested[..3], [4.0, 4.0, 4.0]);
    assert!((rested[3] - 8.0 / 3.0).abs() < 1e-9);
    let monday = json!({"weekdays": [5, 6], "dates": ["2026-12-28"]});
    assert!(days_off(&mut w, &monday));
    assert_eq!(ideal(&mut w, sprint)[..6], [4.0, 4.0, 4.0, 4.0, 2.0, 0.0]);

    for wrong in [
        json!({"weekdays": [0, 1, 2, 3, 4, 5, 6]}),
        json!({"weekdays": [7]}),
        json!({"dates": ["Christmas"]}),
    ] {
        assert!(!days_off(&mut w, &wrong));
    }
    w.member("WEB", BEN, "member");
    w.act(BEN);
    assert!(!days_off(&mut w, &json!({"weekdays": []})));
}

#[test]
fn a_component_hands_new_issues_to_its_lead() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    w.send(
        "/WEB/config",
        json!({"action": "addComponent", "name": "Pier"}),
    );
    let pier = w.named("WEB", "components", "Pier");
    let edit = |lead: &str, assigns: bool| json!({"action": "editComponent", "id": pier, "name": "Pier", "description": "Planks", "leadId": lead, "assigns": assigns});
    assert_eq!(
        w.app.post("/WEB/config", &edit("mia", true)).status,
        422,
        "a stranger leads nothing"
    );
    w.send("/WEB/config", edit("ben", false));
    let task = w.named("WEB", "types", "Task");
    let born = |w: &mut World, assignee: Option<Value>| {
        let mut draft = json!({"typeId": task, "summary": "New", "componentIds": [pier]});
        if let Some(assignee) = assignee {
            draft["assigneeId"] = assignee;
        }
        let id = w.send("/WEB/issues", draft)["id"].as_i64().unwrap();
        w.read(&format!("/issue/{id}"))["issue"]["assigneeId"].clone()
    };
    assert_eq!(born(&mut w, None), Value::Null);
    w.send("/WEB/config", edit("ben", true));
    assert_eq!(born(&mut w, None), "ben");
    assert_eq!(born(&mut w, Some(json!("anna"))), "anna");
    assert_eq!(born(&mut w, Some(Value::Null)), Value::Null);
    let shown = w.config("WEB")["components"][0].clone();
    assert_eq!(
        (&shown["description"], &shown["leadId"], &shown["assigns"]),
        (&json!("Planks"), &json!("ben"), &json!(true))
    );
    w.act(BEN);
    assert_eq!(w.app.post("/WEB/config", &edit("ben", false)).status, 403);
}

#[test]
fn a_sprint_with_open_subtasks_below_finished_work_is_not_completed() {
    let mut w = World::new();
    w.project("WEB");
    let parent = w.issue("WEB", "Parent");
    let subtask = w.named("WEB", "types", "Subtask");
    let child = json!({"typeId": subtask, "summary": "Child", "parentId": parent});
    let child = w.send("/WEB/issues", child)["id"].as_i64().unwrap();
    let sprint = w.send("/WEB/sprints", json!({}))["id"].as_i64().unwrap();
    w.send(
        &format!("/issue/{parent}/move"),
        json!({"sprintId": sprint}),
    );
    let span = json!({"startsAt": 1_000_000, "endsAt": 2_209_600});
    w.send(&format!("/sprint/{sprint}/start"), span);
    let done = w.named("WEB", "statuses", "Done");
    w.send(&format!("/issue/{parent}/move"), json!({"statusId": done}));
    let complete = format!("/sprint/{sprint}/complete");
    let refused = w.app.post(&complete, &json!({}));
    assert_eq!(refused.status, 422);
    assert!(String::from_utf8_lossy(&refused.body).contains("WEB-1"));
    w.send(&format!("/issue/{child}/move"), json!({"statusId": done}));
    assert_eq!(w.send(&complete, json!({}))["state"], "closed");
}

#[test]
fn an_epic_burns_down_sprint_by_sprint() {
    let mut w = World::new();
    w.project("WEB");
    let kind = |w: &mut World, name: &str| w.named("WEB", "types", name);
    let (epic, task) = (kind(&mut w, "Epic"), kind(&mut w, "Task"));
    let epic = json!({"typeId": epic, "summary": "Pier"});
    let epic = w.send("/WEB/issues", epic)["id"].as_i64().unwrap();
    let mut held = Vec::new();
    for points in [3, 5] {
        let draft = json!({"typeId": task, "summary": "Part", "points": points, "parentId": epic});
        held.push(w.send("/WEB/issues", draft)["id"].as_i64().unwrap());
    }
    w.issue("WEB", "Something else");
    let steps = |w: &mut World| w.read("/WEB/reports?kind=epic")["gathered"]["steps"].clone();
    assert_eq!(steps(&mut w), json!([]));
    let sprint = w.send("/WEB/sprints", json!({}))["id"].as_i64().unwrap();
    w.send(
        &format!("/issue/{}/move", held[1]),
        json!({"sprintId": sprint}),
    );
    let span = json!({"startsAt": 1_000_000, "endsAt": 4_000_000_000_i64});
    w.send(&format!("/sprint/{sprint}/start"), span);
    let done = w.named("WEB", "statuses", "Done");
    w.send(
        &format!("/issue/{}/move", held[0]),
        json!({"statusId": done}),
    );
    assert_eq!(
        steps(&mut w),
        json!([{"name": "WEB Sprint 1", "remaining": 5.0, "done": 3.0, "added": 8.0}])
    );
}

#[test]
fn a_workflow_is_drawn_and_keeps_its_places() {
    let mut w = World::new();
    w.project("WEB");
    let change = |body: Value| json!({"change": body, "back": "/WEB/settings"});
    let mut drawn = |body: Value| {
        w.app.visit(Method::Post, "/WEB/config", &change(body));
        match w.app.visit(Method::Get, "/WEB/settings", &json!({})) {
            Answer::Page(screen) => {
                let props: Value = acloud::serde_json::from_str(&screen.props).unwrap();
                props["drawing"].clone()
            }
            other => panic!("{other:?}"),
        }
    };
    let far = json!({"action": "placeStatus", "id": null, "at": [1e9, 0]});
    assert_eq!(drawn(far), json!({}));
    let any = json!({"action": "placeStatus", "id": null, "at": [40.5, -8]});
    assert_eq!(drawn(any), json!({"any": [40.5, -8.0]}));
    let new =
        json!({"action": "addStatus", "name": "Review", "category": "progress", "at": [5, 6]});
    let review = drawn(new);
    let review = review.as_object().unwrap().keys().find(|key| *key != "any");
    let id: i64 = review.unwrap().parse().unwrap();
    let kept = drawn(json!({"action": "deleteStatus", "id": id}));
    assert_eq!(kept[id.to_string()], json!([5.0, 6.0]));
    let cleaned = drawn(json!({"action": "placeStatus", "id": null, "at": [1, 2]}));
    assert_eq!(cleaned, json!({"any": [1.0, 2.0]}));
}

#[test]
fn a_release_has_a_driver_and_people_who_approve_it() {
    let mut w = World::new();
    w.project("REL");
    w.member("REL", BEN, "viewer");
    let ben = "ben";
    let add = |team: Value| json!({"action": "addVersion", "name": "Summer", "team": team});
    let outsider = add(json!({"approvers": ["mia"]}));
    assert_eq!(w.app.post("/REL/config", &outsider).status, 422);
    let reader = add(json!({"driverId": ben}));
    assert_eq!(w.app.post("/REL/config", &reader).status, 422);

    let before = w.app.stand_ins().notifications.len();
    let team = json!({"driverId": "anna", "approvers": [ben, "anna"]});
    w.send("/REL/config", add(team));
    let told: Vec<String> = {
        let held = w.app.stand_ins();
        let sent = held.notifications[before..].iter();
        sent.flat_map(|(to, _)| to.clone()).collect()
    };
    assert_eq!(told, [ben], "whoever asks is not asked by a notice");
    let release = w.read("/REL/releases")[0].clone();
    assert_eq!(release["driverId"], "anna");

    w.act(BEN);
    let address = format!("/REL/releases/{}/approval", release["id"]);
    let say = |state: &str| json!({"state": state, "back": "/REL/releases"});
    w.app.visit(Method::Put, &address, &say("approved"));
    let held = w.read("/REL/releases")[0]["approvers"].clone();
    assert_eq!(
        (&held[0]["state"], &held[1]["state"]),
        (&json!("approved"), &json!("open"))
    );

    w.act(ANNA);
    let change = json!({"action": "updateVersion", "id": release["id"], "name": "Autumn", "description": "", "team": {"approvers": [ben]}});
    w.send("/REL/config", change);
    let kept = w.read("/REL/releases")[0].clone();
    assert_eq!(kept["approvers"].as_array().unwrap().len(), 1);
    assert_eq!(
        kept["approvers"][0]["state"], "approved",
        "a decision stays"
    );
    assert_eq!(kept["driverId"], Value::Null);
    let foreign = w.app.visit(Method::Put, &address, &say("approved"));
    assert!(
        !matches!(foreign, Answer::Redirect(_)),
        "only those who are asked decide"
    );
}

#[test]
fn a_title_of_255_letters_of_any_script_is_kept_whole() {
    let mut w = World::new();
    w.project("WEB");
    for letter in ["ü", "ж", "港", "⚓"] {
        let title = letter.repeat(255);
        let id = w.issue("WEB", &title);
        w.member("WEB", BEN, "member");
        let given = json!({"assigneeId": BEN.0});
        assert_eq!(w.app.patch(&format!("/issue/{id}"), &given).status, 200);
        let detail = w.read(&format!("/issue/{id}"));
        assert_eq!(detail["issue"]["summary"], title);
    }
}
