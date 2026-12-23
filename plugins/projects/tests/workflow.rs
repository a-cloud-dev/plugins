use crate::common::*;
use acloud::serde_json::{Value, json};

fn change(w: &mut World, key: &str, body: Value) -> u16 {
    w.app.post(&format!("/{key}/config"), &body).status
}

fn patch(w: &mut World, id: i64, body: Value) -> Value {
    let response = w.app.patch(&format!("/issue/{id}"), &body);
    w.ok(response)
}

#[test]
fn issue_keys_count_up_per_project_and_keys_are_validated() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    w.issue("WEB", "first");
    w.issue("OPS", "other");
    w.issue("WEB", "second");
    assert_eq!(w.found("order by key asc"), ["OPS-1", "WEB-1", "WEB-2"]);
    for (key, status) in [
        ("web", 409),
        ("W", 422),
        ("1AB", 422),
        ("TOOLONGKEY12", 422),
        ("A-B", 422),
    ] {
        let response = w
            .app
            .post("/", &json!({"key": key, "name": "x", "kind": "scrum"}));
        assert_eq!(response.status, status, "{key}");
    }
}

#[test]
fn the_workflow_allows_only_configured_transitions_and_sets_the_resolution() {
    let mut w = World::new();
    w.project("WFL");
    let id = w.issue("WFL", "Walk");
    let done = w.named("WFL", "statuses", "Done");
    let todo = w.named("WFL", "statuses", "To Do");
    let config = w.config("WFL");
    for transition in config["transitions"].as_array().unwrap() {
        if transition["toStatusId"] == done {
            let body = json!({"action": "removeTransition", "id": transition["id"]});
            assert_eq!(change(&mut w, "WFL", body), 200);
        }
    }
    let refused = w
        .app
        .post(&format!("/issue/{id}/move"), &json!({"statusId": done}));
    assert_eq!(refused.status, 422);
    let body = json!({"action": "addTransition", "name": "Finish", "fromStatusId": todo, "toStatusId": done});
    assert_eq!(change(&mut w, "WFL", body), 200);
    let finished = w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    assert_eq!(finished["issue"]["resolved"], true);
}

#[test]
fn only_administrators_rename_statuses_and_change_their_category() {
    let mut w = World::new();
    w.project("WFL");
    w.member("WFL", BEN, "member");
    let review = w.named("WFL", "statuses", "In Review");
    let body = json!({"action": "renameStatus", "id": review, "name": "QA", "category": "todo"});
    w.act(BEN);
    assert_eq!(change(&mut w, "WFL", body.clone()), 403);
    w.act(ANNA);
    assert_eq!(change(&mut w, "WFL", body), 200);
    assert_eq!(w.named("WFL", "statuses", "QA"), review);
}

#[test]
fn bulk_edit_assigns_labels_only_where_the_user_may_edit() {
    let mut w = World::new();
    w.project("SPR");
    let id = w.issue("SPR", "Backlog work");
    let sprint = w.send("/SPR/sprints", json!({}))["id"].as_i64().unwrap();
    let done = w.send(
        "/issue/bulk",
        json!({"ids": [id], "addLabel": "triage", "patch": {"assigneeId": "anna"}, "sprintId": sprint}),
    );
    assert_eq!(done["changed"], 1);
    let issue = w.read("/SPR/issues/SPR-1")["issue"].clone();
    assert_eq!(issue["labels"], json!(["triage"]));
    assert_eq!(issue["sprintId"], sprint);
    assert_eq!(issue["assigneeId"], "anna");
    w.act(BEN);
    let refused = w.send("/issue/bulk", json!({"ids": [id], "addLabel": "hacked"}));
    assert_eq!(refused["changed"], 0);
}

#[test]
fn releases_track_progress_and_stay_inside_the_project() {
    let mut w = World::new();
    w.project("REL");
    assert_eq!(
        change(
            &mut w,
            "REL",
            json!({"action": "addVersion", "name": "1.0"})
        ),
        200
    );
    let version = w.config("REL")["versions"][0]["id"].as_i64().unwrap();
    let done = w.named("REL", "statuses", "Done");
    for (summary, finished) in [("Ship the signup", true), ("Ship the logout", false)] {
        let id = w.issue("REL", summary);
        let response = w
            .app
            .patch(&format!("/issue/{id}"), &json!({"versionIds": [version]}));
        w.ok(response);
        if finished {
            w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
        }
    }
    let update = |start: &str| json!({"action": "updateVersion", "id": version, "name": "1.0 Aurora", "startDate": start, "releaseDate": "2027-02-01", "description": "First"});
    assert_eq!(change(&mut w, "REL", update("2027-01-01")), 200);
    assert_eq!(change(&mut w, "REL", update("soon")), 422);
    let release = w.read("/REL/releases")[0].clone();
    assert_eq!(release["name"], "1.0 Aurora");
    assert_eq!(release["total"], 2);
    assert_eq!(release["done"], 1);
    let body = json!({"action": "archiveVersion", "id": version, "archived": true});
    assert_eq!(change(&mut w, "REL", body), 200);
    assert_eq!(w.read("/REL/releases")[0]["archived"], true);
    w.act(BEN);
    assert_eq!(w.get("/REL/releases").status, 404);
}

#[test]
fn a_sprint_runs_from_start_to_report_and_completion() {
    let mut w = World::new();
    w.project("SPR");
    let first = w.issue("SPR", "one");
    let second = w.issue("SPR", "two");
    let sprint = w.send("/SPR/sprints", json!({}))["id"].as_i64().unwrap();
    for id in [first, second] {
        w.send("/issue/bulk", json!({"ids": [id], "sprintId": sprint}));
    }
    w.send(
        &format!("/sprint/{sprint}/start"),
        json!({"goal": "Ship", "startsAt": 1_797_724_800_i64, "endsAt": 1_798_934_400_i64}),
    );
    let done = w.named("SPR", "statuses", "Done");
    w.send(&format!("/issue/{first}/move"), json!({"statusId": done}));
    let board = w.read("/SPR/board");
    assert_eq!(board["issues"].as_array().unwrap().len(), 2);
    let report = w.read(&format!("/SPR/reports?sprint={sprint}"));
    assert!(report.is_object());
    w.send(&format!("/sprint/{sprint}/complete"), json!({}));
    let backlog = w.read("/SPR/backlog");
    assert_eq!(keys(&backlog["issues"]), ["SPR-2"]);
    assert_eq!(w.read("/SPR/roadmap")["epics"], json!([]));
}

#[test]
fn logged_work_adds_up_and_is_deleted_by_its_author_or_an_administrator() {
    let mut w = World::new();
    w.project("LOG");
    w.member("LOG", BEN, "member");
    w.member("LOG", MIA, "member");
    let id = w.issue("LOG", "work");
    w.act(BEN);
    let detail = w.send(&format!("/issue/{id}/worklogs"), json!({"minutes": 30}));
    let log = detail["worklogs"][0]["id"].as_i64().unwrap();
    w.act(MIA);
    assert_eq!(w.app.delete(&format!("/worklog/{log}")).status, 404);
    w.act(BEN);
    let response = w.app.delete(&format!("/worklog/{log}"));
    w.ok(response);
}

#[test]
fn comments_are_edited_by_their_author_and_deleted_by_author_or_administrator() {
    let mut w = World::new();
    w.project("COM");
    w.member("COM", BEN, "member");
    let id = w.issue("COM", "talk");
    w.act(BEN);
    let detail = w.send(
        &format!("/issue/{id}/comments"),
        json!({"body": doc("first")}),
    );
    let comment = detail["comments"][0]["id"].as_i64().unwrap();
    w.act(ANNA);
    let edit = w.app.put(
        &format!("/comment/{comment}"),
        &json!({"body": doc("changed")}),
    );
    assert!(edit.status == 403 || edit.status == 404);
    let response = w.app.delete(&format!("/comment/{comment}"));
    w.ok(response);
}

#[test]
fn a_flag_is_set_found_and_taken_away() {
    let mut w = World::new();
    w.project("WEB");
    let issue = w.issue("WEB", "Crane is stuck");
    w.issue("WEB", "Crane runs");
    let flagged = patch(&mut w, issue, json!({"flagged": true}));
    assert_eq!(flagged["issue"]["flagged"], true);
    assert_eq!(flagged["activity"][0]["field"], "flag");
    assert_eq!(w.found("flagged is not empty"), ["WEB-1"]);
    patch(&mut w, issue, json!({"flagged": false}));
    assert!(w.found("flagged is not empty").is_empty());
}

fn voyage() -> (World, i64, Vec<i64>) {
    let mut w = World::new();
    w.send("/", json!({"key": "REP", "name": "Pier", "kind": "scrum"}));
    let sprint = w.send("/REP/sprints", json!({}))["id"].as_i64().unwrap();
    let ids: Vec<i64> = ["done", "open", "late", "gone"]
        .iter()
        .map(|name| w.issue("REP", name))
        .collect();
    let put = |w: &mut World, id: i64, to: Value| w.send(&format!("/issue/{id}/move"), to);
    for id in [ids[0], ids[1], ids[3]] {
        patch(&mut w, id, json!({"points": 2, "originalEstimate": 60}));
        put(&mut w, id, json!({"sprintId": sprint}));
    }
    let start = json!({"goal": "", "startsAt": 1_000_000, "endsAt": 4_000_000_000_i64});
    w.send(&format!("/sprint/{sprint}/start"), start);
    put(&mut w, ids[2], json!({"sprintId": sprint}));
    put(&mut w, ids[3], json!({"sprintId": null}));
    for name in ["In Progress", "Done"] {
        let status = w.named("REP", "statuses", name);
        put(&mut w, ids[0], json!({"statusId": status}));
    }
    let entry = json!({"minutes": 30, "workedOn": "2026-12-01", "note": ""});
    w.send(&format!("/issue/{}/worklogs", ids[0]), entry);
    (w, sprint, ids)
}

#[test]
fn the_sprint_report_tells_what_was_done_left_added_and_removed() {
    let (mut w, sprint, ids) = voyage();
    let keys = |list: &Value| -> Vec<String> {
        let rows = list.as_array().unwrap().iter();
        rows.map(|row| row["key"].as_str().unwrap().to_owned())
            .collect()
    };
    let outcome = w.read(&format!("/REP/reports?kind=sprint&sprint={sprint}"))["outcome"].clone();
    assert_eq!(keys(&outcome["done"]), ["REP-1"]);
    assert_eq!(keys(&outcome["open"]), ["REP-2", "REP-3"]);
    assert_eq!(keys(&outcome["removed"]), ["REP-4"]);
    assert!(
        outcome["added"]
            .as_array()
            .unwrap()
            .contains(&json!(ids[2]))
    );
    std::thread::sleep(std::time::Duration::from_millis(1100));
    w.send(&format!("/sprint/{sprint}/complete"), json!({}));
    let renamed = json!({"name": "First voyage"});
    w.put(&format!("/sprint/{sprint}"), renamed);
    for kind in ["sprint", "burndown"] {
        let report = w.read(&format!("/REP/reports?kind={kind}&sprint={sprint}"));
        let counted = (&report["sprintDone"], &report["sprintOpen"]);
        assert_eq!(counted, (&json!(1), &json!(2)), "{kind}");
    }
    let outcome = w.read(&format!("/REP/reports?kind=sprint&sprint={sprint}"))["outcome"].clone();
    assert_eq!(keys(&outcome["open"]), ["REP-2", "REP-3"]);
    assert_eq!(keys(&outcome["removed"]), ["REP-4"]);
}

#[test]
fn reports_tell_how_long_work_takes_and_who_carries_it() {
    let (mut w, sprint, _) = voyage();
    w.send(&format!("/sprint/{sprint}/complete"), json!({}));
    let cycle = w.read("/REP/reports?kind=cycle")["cycle"].clone();
    assert_eq!(
        (&cycle["count"], &cycle["issues"][0]["key"]),
        (&json!(1), &json!("REP-1"))
    );
    let stays = w.read("/REP/reports?kind=stays")["stays"].clone();
    assert_eq!(
        (&stays[0]["status"], &stays[0]["issues"]),
        (&json!("To Do"), &json!(4))
    );
    let loads = w.read("/REP/reports?kind=loads")["loads"].clone();
    assert_eq!(
        (&loads[0]["issues"], &loads[0]["points"]),
        (&json!(3), &json!(4.0))
    );
    let tracked = w.read("/REP/reports?kind=tracked")["tracked"].clone();
    assert_eq!(
        (&tracked[0]["key"], &tracked[0]["spent"]),
        (&json!("REP-1"), &json!(30))
    );
    w.act(BEN);
    assert_eq!(w.get("/REP/reports?kind=loads").status, 404);
}

fn gated() -> (World, i64, i64) {
    let mut w = World::new();
    w.project("GAT");
    w.member("GAT", BEN, "member");
    let (done, started) = (
        w.named("GAT", "statuses", "Done"),
        w.named("GAT", "statuses", "In Progress"),
    );
    let config = w.config("GAT");
    let way = |to: i64| {
        let all = config["transitions"].as_array().unwrap();
        all.iter().find(|t| t["toStatusId"] == to).unwrap()["id"].clone()
    };
    let gate = |w: &mut World, to: i64, gate: Value| {
        change(
            w,
            "GAT",
            json!({"action": "setGate", "id": way(to), "gate": gate}),
        )
    };
    let wanted = json!({"who": "assignee", "needs": ["dueDate", "children"], "assign": "reporter"});
    assert_eq!(gate(&mut w, done, wanted), 200);
    assert_eq!(gate(&mut w, started, json!({"assign": "me"})), 200);
    assert_eq!(gate(&mut w, done, json!({"needs": ["field:999"]})), 422);
    (w, done, started)
}

#[test]
fn a_step_can_name_who_may_take_it_what_it_needs_and_who_gets_the_issue() {
    let (mut w, done, started) = gated();
    let id = w.issue("GAT", "Paint the mast");
    let subtask = w.named("GAT", "types", "Subtask");
    let below = json!({"typeId": subtask, "summary": "Buy paint", "parentId": id});
    let below = w.send("/GAT/issues", below)["id"].as_i64().unwrap();
    let to = |w: &mut World, id: i64, status: i64| {
        let answer = w
            .app
            .post(&format!("/issue/{id}/move"), &json!({"statusId": status}));
        (answer.status, String::from_utf8(answer.body).unwrap())
    };
    assert!(to(&mut w, id, done).1.contains("Only the assignee"));
    let task = w.named("GAT", "types", "Task");
    let ready = json!({"typeId": task, "summary": "Ready at once", "statusId": done});
    assert_eq!(w.app.post("/GAT/issues", &ready).status, 422);
    let ready = json!({"typeId": task, "summary": "Ready at once", "statusId": done,
        "assigneeId": ANNA.0, "dueDate": "2027-01-15"});
    w.send("/GAT/issues", ready);
    let offered = w.read(&format!("/issue/{id}"))["transitions"].to_string();
    assert!(
        !offered.contains(&format!("\"toStatusId\":{done}")),
        "{offered}"
    );
    w.act(BEN);
    assert_eq!(to(&mut w, id, started).0, 200);
    assert_eq!(
        w.read(&format!("/issue/{id}"))["issue"]["assigneeId"],
        BEN.0
    );
    let refused = to(&mut w, id, done);
    assert!(
        refused
            .1
            .contains("Needed first: All issues below done, Due date."),
        "{refused:?}"
    );
    patch(&mut w, id, json!({"dueDate": "2027-01-15"}));
    patch(
        &mut w,
        below,
        json!({"assigneeId": BEN.0, "dueDate": "2027-01-10"}),
    );
    assert_eq!(to(&mut w, below, done).0, 200);
    assert_eq!(to(&mut w, id, done).0, 200);
    assert_eq!(
        w.read(&format!("/issue/{id}"))["issue"]["assigneeId"],
        ANNA.0
    );
}
