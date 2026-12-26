use crate::common::*;
use acloud::serde_json::{Value, json};

fn patch(w: &mut World, id: i64, body: Value) -> Value {
    let response = w.app.patch(&format!("/issue/{id}"), &body);
    w.ok(response)
}

fn patch_status(w: &mut World, id: i64, body: Value) -> u16 {
    w.app.patch(&format!("/issue/{id}"), &body).status
}

#[test]
fn custom_fields_stay_typed_and_configuration_needs_an_administrator() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let add = json!({"action": "addField", "name": "Effort", "kind": "number", "options": []});
    w.act(BEN);
    assert_eq!(w.app.post("/WEB/config", &add).status, 403);
    w.act(ANNA);
    let config = w.send("/WEB/config", add);
    let field = config["fields"][0]["id"].as_i64().unwrap().to_string();
    let id = w.issue("WEB", "one");
    let detail = patch(&mut w, id, json!({"values": {field.clone(): 3}}));
    assert_eq!(detail["values"][&field].as_f64(), Some(3.0));
    assert_eq!(
        patch_status(&mut w, id, json!({"values": {field: "many"}})),
        422
    );
    let wip = json!({"action": "setColumns", "columns": [{"name": "Only", "wipLimit": 2, "statusIds": []}]});
    assert_eq!(w.app.post("/WEB/config", &wip).status, 422);
}

fn the_sprint_is_reported(w: &mut World, sprint: i64) {
    let report = w.read(&format!("/WEB/reports?sprint={sprint}"));
    assert_eq!(report["velocity"].as_array().unwrap().len(), 1);
    assert_eq!(report["velocity"][0]["completed"].as_f64(), Some(5.0));
    assert!(!report["burndown"].as_array().unwrap().is_empty());
    let flow = report["flow"].as_array().unwrap();
    assert_eq!(flow.len(), 30);
    let today = flow.last().unwrap();
    assert_eq!((&today["todo"], &today["done"]), (&json!(1), &json!(1)));
    assert_eq!(flow[0]["todo"], 0);
    let today = report["throughput"].as_array().unwrap().last().unwrap();
    assert_eq!(
        (&today["created"], &today["resolved"]),
        (&json!(2), &json!(1))
    );
}

#[test]
fn sprints_start_once_and_completing_moves_open_issues_on() {
    let mut w = World::new();
    w.project("WEB");
    let one = w.issue("WEB", "one");
    let two = w.issue("WEB", "two");
    let first = w.send("/WEB/sprints", json!({}));
    assert_eq!(first["name"], "WEB Sprint 1");
    let first = first["id"].as_i64().unwrap();
    let second = w.send("/WEB/sprints", json!({"name": "Next"}))["id"]
        .as_i64()
        .unwrap();
    for id in [one, two] {
        w.send(&format!("/issue/{id}/move"), json!({"sprintId": first}));
    }
    patch(&mut w, one, json!({"points": 5}));
    let start = json!({"goal": "ship", "startsAt": 1_000_000, "endsAt": 2_209_600});
    let started = w.send(&format!("/sprint/{first}/start"), start.clone());
    assert_eq!(started["state"], "active");
    assert_eq!(started["committedPoints"].as_f64(), Some(5.0));
    let again = w.app.post(&format!("/sprint/{second}/start"), &start);
    assert_eq!(again.status, 422);
    let done = w.named("WEB", "statuses", "Done");
    w.send(&format!("/issue/{one}/move"), json!({"statusId": done}));
    let closed = w.send(
        &format!("/sprint/{first}/complete"),
        json!({"moveTo": second}),
    );
    assert_eq!(closed["state"], "closed");
    assert_eq!(closed["completedPoints"].as_f64(), Some(5.0));
    assert_eq!(
        w.read(&format!("/issue/{two}"))["issue"]["sprintId"],
        second
    );
    assert_eq!(w.read(&format!("/issue/{one}"))["issue"]["sprintId"], first);
    the_sprint_is_reported(&mut w, first);
}

#[test]
fn changes_are_logged_and_the_assignee_is_notified() {
    let mut w = World::new();
    w.project("WEB");
    w.member("WEB", BEN, "member");
    let id = w.issue("WEB", "one");
    let detail = patch(
        &mut w,
        id,
        json!({"summary": "renamed", "priority": 5, "assigneeId": "ben",
            "labels": ["ui", "UI", "api"], "dueDate": "2027-01-31"}),
    );
    assert_eq!(detail["issue"]["labels"], json!(["ui", "api"]));
    let activity = detail["activity"].as_array().unwrap();
    for field in ["summary", "priority", "assignee", "labels", "dueDate"] {
        assert!(activity.iter().any(|a| a["field"] == field), "{field}");
    }
    let summary = activity.iter().find(|a| a["field"] == "summary").unwrap();
    assert_eq!(summary["oldValue"], "one");
    assert_eq!(summary["newValue"], "renamed");
    assert_eq!(patch_status(&mut w, id, json!({"priority": 9})), 422);
    assert_eq!(
        patch_status(&mut w, id, json!({"assigneeId": "nobody"})),
        422
    );
}

#[test]
fn hierarchy_and_links_follow_the_rules() {
    let mut w = World::new();
    w.project("WEB");
    let mut parent = Value::Null;
    let mut ids = Vec::new();
    for (summary, kind) in [("epic", "Epic"), ("story", "Story"), ("sub", "Subtask")] {
        let kind = w.named("WEB", "types", kind);
        let made = w.send(
            "/WEB/issues",
            json!({"typeId": kind, "summary": summary, "parentId": parent}),
        );
        parent = made["id"].clone();
        ids.push(made["id"].as_i64().unwrap());
    }
    let task = w.named("WEB", "types", "Task");
    let bad = w.app.post(
        "/WEB/issues",
        &json!({"typeId": task, "summary": "x", "parentId": parent}),
    );
    assert_eq!(bad.status, 422);
    let story = w.send(
        &format!("/issue/{}/links", ids[1]),
        json!({"issue": "web-1", "kind": "blocks"}),
    );
    assert_eq!(story["links"][0]["outward"], true);
    assert_eq!(story["subtasks"].as_array().unwrap().len(), 1);
    assert_eq!(
        w.read(&format!("/issue/{}", ids[0]))["links"][0]["outward"],
        false
    );
}

#[test]
fn ranking_places_issues_between_neighbours() {
    let mut w = World::new();
    w.project("WEB");
    let ids: Vec<i64> = (0..6).map(|n| w.issue("WEB", &format!("i{n}"))).collect();
    w.send(
        &format!("/issue/{}/move", ids[5]),
        json!({"beforeId": ids[0]}),
    );
    w.send(
        &format!("/issue/{}/move", ids[0]),
        json!({"afterId": ids[3], "beforeId": ids[4]}),
    );
    assert_eq!(
        w.found("project = WEB ORDER BY rank ASC"),
        ["WEB-6", "WEB-2", "WEB-3", "WEB-4", "WEB-1", "WEB-5"]
    );
}

#[test]
fn removing_a_parent_a_sprint_or_columns_keeps_the_issues() {
    let mut w = World::new();
    w.project("WEB");
    let epic = w.named("WEB", "types", "Epic");
    let parent = w.send("/WEB/issues", json!({"typeId": epic, "summary": "epic"}));
    let parent = parent["id"].as_i64().unwrap();
    let story = w.named("WEB", "types", "Story");
    let child = w.send(
        "/WEB/issues",
        json!({"typeId": story, "summary": "child", "parentId": parent}),
    );
    let child = child["id"].as_i64().unwrap();
    let sprint = w.send("/WEB/sprints", json!({}))["id"].as_i64().unwrap();
    w.send(&format!("/issue/{child}/move"), json!({"sprintId": sprint}));
    let response = w.app.delete(&format!("/sprint/{sprint}"));
    w.ok(response);
    let response = w.app.delete(&format!("/issue/{parent}"));
    w.ok(response);
    let issue = w.read(&format!("/issue/{child}"))["issue"].clone();
    assert_eq!(issue["sprintId"], Value::Null);
    assert_eq!(issue["parentId"], Value::Null);
    let statuses: Vec<Value> = w.config("WEB")["statuses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].clone())
        .collect();
    w.send(
        "/WEB/config",
        json!({"action": "setColumns", "columns": [{"name": "All", "statusIds": statuses}]}),
    );
    let response = w.app.delete("/WEB");
    w.ok(response);
}

#[test]
fn a_long_backlog_comes_in_portions_and_filters_all_of_it() {
    let mut w = World::new();
    w.project("WEB");
    w.issue("WEB", "Seed");
    let many = r#"INSERT INTO "issue" ("project_id", "number", "type_id", "summary",
        "description_text", "status_id", "priority", "rank", "labels", "points", "created_at", "updated_at")
        SELECT "project_id", 100 + n, "type_id", concat('Item ', cast(n AS text)), '', "status_id", 3,
          concat('z', cast(10000 + n AS text)), '[]', 1, 0, 0
        FROM "issue", (SELECT cast(jsonb_array_elements_text($1) AS bigint) AS n) x
        WHERE "summary" = 'Seed'"#;
    let numbers: Vec<i64> = (1..=450).collect();
    w.app
        .run(|| {
            acloud::db::statement(many)
                .bind(acloud::http::Json(json!(numbers)))
                .execute()
        })
        .expect("rows");
    let first = w.read("/WEB/backlog");
    assert_eq!(first["issues"].as_array().unwrap().len(), 100);
    assert_eq!(
        (&first["total"], &first["points"]),
        (&json!(451), &json!(450.0))
    );
    let more = w.read("/WEB/backlog?shown=400");
    assert_eq!(more["issues"].as_array().unwrap().len(), 400);
    let last = w.read("/WEB/backlog?text=item%20450");
    assert_eq!(last["issues"][0]["summary"], "Item 450");
    assert_eq!(w.read("/WEB/backlog?text=100%25")["total"], 0);
    assert_eq!(w.read("/WEB/backlog?mine=true")["total"], 0);
    assert_eq!(w.read("/WEB/backlog?epic=none")["total"], 451);
}

#[test]
fn a_new_project_can_start_with_examples_that_fill_every_screen() {
    let mut w = World::new();
    let body = json!({"key": "DEMO", "name": "Demo", "kind": "scrum", "examples": true});
    w.send("/", body);
    let board = w.read("/DEMO/board");
    assert_eq!(board["issues"].as_array().unwrap().len(), 4);
    let backlog = w.read("/DEMO/backlog");
    assert_eq!(backlog["sprints"].as_array().unwrap().len(), 2);
    assert_eq!(backlog["total"], 3);
    assert_eq!(
        w.read("/DEMO/roadmap")["epics"].as_array().unwrap().len(),
        2
    );
    let report = w.read("/DEMO/reports");
    assert_eq!(report["velocity"][0]["completed"], 10.0);
    assert!(!report["burndown"].as_array().unwrap().is_empty());
    let body = json!({"key": "KAN", "name": "Demo", "kind": "kanban", "examples": true});
    w.send("/", body);
    assert!(w.read("/KAN/board")["issues"].as_array().unwrap().len() > 5);
}

#[test]
fn sprints_run_side_by_side_and_know_their_capacity() {
    let mut w = World::new();
    w.send(
        "/",
        json!({"key": "TWO", "name": "Two teams", "kind": "scrum"}),
    );
    let start = json!({"goal": "", "startsAt": 1_000_000, "endsAt": 2_209_600});
    for team in ["North", "South"] {
        let sprint = w.send("/TWO/sprints", json!({"name": team}));
        let sprint = sprint["id"].as_i64().unwrap();
        let issue = w.issue("TWO", team);
        w.send(&format!("/issue/{issue}/move"), json!({"sprintId": sprint}));
        w.send(&format!("/sprint/{sprint}/start"), start.clone());
        let path = format!("/sprint/{sprint}");
        let named = w.put(&path, json!({"name": team, "capacity": 20.0}));
        assert_eq!(named["capacity"].as_f64(), Some(20.0));
        let wrong = json!({"name": team, "capacity": -1.0});
        assert_eq!(w.app.put(&path, &wrong).status, 422);
    }
    let board = w.read("/TWO/board");
    assert_eq!(board["sprints"].as_array().unwrap().len(), 2);
    assert_eq!(board["issues"].as_array().unwrap().len(), 2);
}

#[test]
fn a_sprint_is_planned_ahead_and_a_running_one_can_last_longer() {
    let mut w = World::new();
    w.project("DAY");
    w.member("DAY", crate::common::BEN, "member");
    let issue = w.issue("DAY", "One");
    let id = w.send("/DAY/sprints", json!({}))["id"].clone();
    let path = format!("/sprint/{id}");
    let dated =
        |from: i64, to: i64| json!({"name": "Ropes", "span": {"startsAt": from, "endsAt": to}});
    let planned = w.put(&path, dated(1_800_000_000, 1_801_209_600));
    assert_eq!(planned["startsAt"], json!(1_800_000_000));
    let backwards = dated(1_801_209_600, 1_800_000_000);
    assert_eq!(w.app.put(&path, &backwards).status, 422);
    let named = w.put(&path, json!({"name": "Ropes and flags"}));
    assert_eq!(named["endsAt"], json!(1_801_209_600));
    w.send(&format!("/issue/{issue}/move"), json!({"sprintId": id}));
    let start = json!({"startsAt": 1_800_000_000, "endsAt": 1_801_209_600});
    w.send(&format!("{path}/start"), start);
    let longer = w.put(&path, dated(1_800_000_000, 1_801_814_400));
    assert_eq!(longer["endsAt"], json!(1_801_814_400));
    let bare = json!({"name": "Ropes", "span": null});
    assert_eq!(w.app.put(&path, &bare).status, 422);
    w.act(crate::common::BEN);
    let later = dated(1_800_000_000, 1_802_419_200);
    assert_eq!(w.app.put(&path, &later).status, 403);
    let same = dated(1_800_000_000, 1_801_814_400);
    assert_eq!(w.app.put(&path, &same).status, 200);
}

#[test]
fn two_sprints_run_side_by_side_on_one_board() {
    let mut w = World::new();
    w.send(
        "/",
        json!({"key": "PAR", "name": "Parallel", "kind": "scrum"}),
    );
    for name in ["Quay", "Deck"] {
        let issue = w.issue("PAR", name);
        let sprint = w.send("/PAR/sprints", json!({"name": name}))["id"].clone();
        w.send(&format!("/issue/{issue}/move"), json!({"sprintId": sprint}));
        let span = json!({"goal": "", "startsAt": 1_000_000, "endsAt": 2_209_600});
        w.send(&format!("/sprint/{sprint}/start"), span);
    }
    let board = w.read("/PAR/board");
    assert_eq!(board["sprints"].as_array().unwrap().len(), 2);
    assert_eq!(board["issues"].as_array().unwrap().len(), 2);
}
