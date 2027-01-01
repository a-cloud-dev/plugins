use crate::common::*;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};
use projects::signals::{ITEM_CHANGED, ITEM_REMOVED, PROJECT_REMOVED};

#[test]
fn issues_import_from_csv_and_export_without_formula_injection() {
    let mut w = World::new();
    w.project("CSV");
    w.issue("CSV", "Existing issue");
    let file = "Summary,Type,Priority,Labels,Points,Due\n\
                Plan the launch,Story,high,\"alpha beta\",3,2027-01-15\n\
                =HYPERLINK(\"http://evil\"),Task,,,,\n\
                ,Task,,,,\n\
                Broken type,Dragon,,,,\n";
    let imported = w.send("/CSV/import", json!({"csv": file}));
    assert_eq!(imported["created"], 2);
    assert_eq!(imported["failed"].as_array().unwrap().len(), 2);
    w.act(BEN);
    assert_eq!(w.app.post("/CSV/import", &json!({"csv": file})).status, 404);
    assert_eq!(
        String::from_utf8(w.get("/export?q=project%20%3D%20CSV").body)
            .unwrap()
            .lines()
            .count(),
        1
    );
    w.act(ANNA);
    let text = String::from_utf8(w.get("/export?q=project%20%3D%20CSV").body).unwrap();
    assert!(text.starts_with("Key,Type,Title,Status,Priority,Assignee,Labels,Points,Due"));
    assert!(text.contains("Plan the launch"));
    assert!(text.contains("'=HYPERLINK"));
    assert!(!text.contains(",=HYPERLINK"));
}

#[test]
fn an_import_takes_descriptions_and_epics() {
    let mut w = World::new();
    w.project("CSV");
    let file = "Type,Summary,Description\nEpic,Harbour,\"First line\n\nThird line\"\n";
    let imported = w.send("/CSV/import", json!({"csv": file}));
    assert_eq!(
        (&imported["created"], &imported["failed"]),
        (&json!(1), &json!([]))
    );
    assert_eq!(w.found("description ~ third AND type = Epic"), ["CSV-1"]);
    let detail = w.read("/CSV/issues/CSV-1");
    assert_eq!(
        detail["description"]["content"].as_array().unwrap().len(),
        3
    );
}

#[test]
fn an_export_from_elsewhere_keeps_people_status_and_parents() {
    let mut w = World::new();
    w.project("MOV");
    w.member("MOV", BEN, "member");
    let epic = w.named("MOV", "types", "Epic");
    w.send(
        "/MOV/issues",
        json!({"typeId": epic, "summary": "Here already"}),
    );
    let file = "Summary,Issue key,Issue id,Issue Type,Status,Priority,Assignee,Due Date,Labels,Labels,Custom field (Story Points),Parent id,Custom field (Epic Link)\n\
                Paint the pier,OLD-3,103,Task,Done,High,Ben,24/Dec/26 12:00 AM,red,blue,5.0,,OLD-1\n\
                Harbour,OLD-1,101,Epic,To Do,Medium,,,,,,,\n\
                Buy a brush,OLD-4,104,Sub-task,In Progress,Low,Mia,,,,,103,\n\
                Add a bench,OLD-5,105,Task,Waiting,Low,,,,,,,MOV-1\n\
                Lost,OLD-6,106,Task,To Do,Low,,,,,,,OLD-99\n";
    let imported = w.send("/MOV/import", json!({"csv": file}));
    assert_eq!(imported["created"], 5, "{imported}");
    assert_eq!(imported["failed"], json!([]));
    let rows: Vec<&Value> = imported["notes"].as_array().unwrap().iter().collect();
    let rows: Vec<&Value> = rows.iter().map(|note| &note["row"]).collect();
    assert_eq!(rows, [&json!(0), &json!(4), &json!(5), &json!(6)]);
    assert_eq!(
        w.found(
            "status = Done AND assignee = ben AND labels = blue AND points = 5 AND due = 2026-12-24"
        ),
        ["MOV-2"]
    );
    assert_eq!(w.found("parent = MOV-3"), ["MOV-2"]);
    assert_eq!(w.found("parent = MOV-2"), ["MOV-4"]);
    assert_eq!(w.found("parent = MOV-1"), ["MOV-5"]);
    assert_eq!(w.found("resolution is not empty"), ["MOV-2"]);
    let text = String::from_utf8(w.get("/export?q=key%20%3D%20MOV-2").body).unwrap();
    assert!(text.trim_end().ends_with("2026-12-24,MOV-3"), "{text}");
}

fn does(kind: &str, argument: &str) -> Value {
    json!({"actions": [{"kind": kind, "argument": argument}]})
}

fn add_rules(w: &mut World, done: i64) {
    for rule in [
        json!({"name": "Triage", "event": "created", "steps": [does("label", "triage")]}),
        json!({"name": "Urgent", "event": "created", "steps": [does("priority", "5")]}),
        json!({"name": "Thanks", "event": "moved", "toStatusId": done, "steps": [does("comment", "Shipped, thank you")]}),
    ] {
        w.send("/AUTO/rules", rule);
    }
}

#[test]
fn rules_act_on_created_and_moved_issues_and_only_administrators_manage_them() {
    let mut w = World::new();
    w.project("AUTO");
    w.member("AUTO", BEN, "member");
    let done = w.named("AUTO", "statuses", "Done");
    add_rules(&mut w, done);
    let bad = json!({"name": "Bad", "event": "created", "steps": [does("priority", "9")]});
    assert_eq!(w.app.post("/AUTO/rules", &bad).status, 422);
    w.act(BEN);
    assert_eq!(w.get("/AUTO/rules").status, 403);
    let id = w.issue("AUTO", "Fix the roof");
    w.app.run_jobs().unwrap();
    let issue = w.read(&format!("/issue/{id}"))["issue"].clone();
    assert_eq!(issue["labels"], json!(["triage"]));
    assert_eq!(issue["priority"], 5);
    w.send(&format!("/issue/{id}/move"), json!({"statusId": done}));
    w.app.run_jobs().unwrap();
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["comments"][0]["bodyText"], "Shipped, thank you");
}

#[test]
fn a_rule_stops_when_its_creator_loses_the_right() {
    let mut w = World::new();
    w.project("AUTO");
    w.member("AUTO", BEN, "admin");
    let done = w.named("AUTO", "statuses", "Done");
    add_rules(&mut w, done);
    w.act(BEN);
    let members = w.read("/AUTO/members");
    let anna = members
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["userId"] == "anna")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let response = w.app.delete(&format!("/AUTO/members/{anna}"));
    w.ok(response);
    let id = w.issue("AUTO", "Later");
    w.app.run_jobs().unwrap();
    assert_eq!(
        w.read(&format!("/issue/{id}"))["issue"]["labels"],
        json!([])
    );
}

#[test]
fn a_dashboard_shows_gadgets_over_the_issues_the_user_can_see() {
    let mut w = World::new();
    w.project("DASH");
    w.issue("DASH", "Count me");
    w.issue("DASH", "Count me too");
    w.send(
        "/dashboard/gadgets",
        json!({"title": "All issues", "kind": "list", "query": ""}),
    );
    let counted = w.send(
        "/dashboard/gadgets",
        json!({"title": "By status", "kind": "count", "query": "project = DASH", "groupBy": "status"}),
    );
    let shown = w.read("/dashboard");
    assert_eq!(shown[0]["total"], 2);
    assert_eq!(shown[1]["buckets"], json!([{"label": "To Do", "count": 2}]));
    let gadget = counted["id"].as_i64().unwrap();
    w.act(BEN);
    assert_eq!(w.read("/dashboard"), json!([]));
    assert_eq!(
        w.app.delete(&format!("/dashboard/gadgets/{gadget}")).status,
        404
    );
    w.send(
        "/dashboard/gadgets",
        json!({"title": "Mine", "kind": "list", "query": ""}),
    );
    assert_eq!(w.read("/dashboard")[0]["total"], 0);
}

#[test]
fn events_search_entries_and_notifications_follow_the_issue() {
    let mut w = World::new();
    w.project("EVT");
    w.member("EVT", BEN, "member");
    let id = w.issue("EVT", "Watch me");
    let response = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"assigneeId": "ben"}));
    w.ok(response);
    {
        let held = w.app.stand_ins();
        let names: Vec<_> = held.events.iter().map(|e| format!("{e:?}")).collect();
        assert!(
            names.iter().any(|e| e.contains(ITEM_CHANGED.name())),
            "{names:?}"
        );
        assert!(
            held.notifications
                .iter()
                .any(|(to, _)| to.contains(&"ben".to_owned()))
        );
    }
    let batch = w.app.search_entries(None, 10).unwrap();
    assert_eq!(batch.entries.len(), 1);
    let entry = id.to_string();
    let finds: Vec<bool> = [ANNA, BEN, MIA]
        .iter()
        .map(|person| w.app.stand_ins().finds(person.0, &entry))
        .collect();
    assert_eq!(finds, [true, true, false]);
    let response = w.app.delete(&format!("/issue/{id}"));
    w.ok(response);
    let response = w.app.delete("/EVT");
    w.ok(response);
    let held = w.app.stand_ins();
    let names: Vec<_> = held.events.iter().map(|e| format!("{e:?}")).collect();
    for event in [ITEM_REMOVED.name(), PROJECT_REMOVED.name()] {
        assert!(
            names.iter().any(|e| e.contains(event)),
            "{event}: {names:?}"
        );
    }
}

#[test]
fn a_removed_person_is_forgotten() {
    let mut w = World::new();
    w.project("GONE");
    w.member("GONE", BEN, "member");
    let id = w.issue("GONE", "Assigned");
    let response = w
        .app
        .patch(&format!("/issue/{id}"), &json!({"assigneeId": "ben"}));
    w.ok(response);
    let nobody = acloud::farewell::GivenTo::Nobody;
    w.app.stand_ins().remove_person("ben", nobody);
    w.app
        .deliver(acloud::events::platform::PERSON_REMOVED, "ben")
        .unwrap();
    assert_eq!(
        w.read(&format!("/issue/{id}"))["issue"]["assigneeId"],
        Value::Null
    );
}

#[test]
fn a_reminder_says_today_tomorrow_or_that_it_is_late() {
    use projects::signals::due_kind;
    assert_eq!(due_kind("2026-12-27", "2026-12-28"), "due_past");
    assert_eq!(due_kind("2026-12-28", "2026-12-28"), "due_today");
    assert_eq!(due_kind("2027-01-01", "2026-12-31"), "due_tomorrow");
}

#[test]
fn reminders_go_out_once_for_issues_that_are_due() {
    let mut w = World::new();
    w.wake(ANNA);
    w.project("DUE");
    let id = w.issue("DUE", "Soon");
    let response = w.app.patch(
        &format!("/issue/{id}"),
        &json!({"assigneeId": "anna", "dueDate": "2020-01-01"}),
    );
    w.ok(response);
    let before = w.app.stand_ins().notifications.len();
    w.app.run_job("remind_due", "null").unwrap();
    w.app.run_job("remind_due", "null").unwrap();
    let told = &w.app.stand_ins().notifications[before..];
    let kinds: Vec<&str> = told.iter().map(|(_, one)| one.kind.as_str()).collect();
    assert_eq!(kinds, ["due_past"]);
}

#[test]
fn a_workbook_holds_numbers_and_days_and_no_formula() {
    let mut w = World::new();
    w.project("XLS");
    let file = "Summary,Priority,Points,Due\n\
                \"=1+1 & <b>\",high,2.5,2027-01-15\n";
    w.send("/XLS/import", json!({"csv": file}));
    let address = "/XLS/issues?export=excel";
    let Answer::Page(screen) = w.app.visit(Method::Get, address, &json!({})) else {
        panic!("no page");
    };
    let shown = screen.files.iter().find(|file| file.key == "issues.xlsx");
    let FileSource::Blob(blob) = &shown.unwrap().source else {
        panic!("no blob");
    };
    let bytes = w.app.run(|| acloud::blobs::get(blob)?.bytes()).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    for part in [
        r#"<c r="A2" s="0" t="inlineStr"><is><t xml:space="preserve">XLS-1</t>"#,
        r#"preserve">=1+1 &amp; &lt;b&gt;</t>"#,
        r#"preserve">High</t>"#,
        r#"<c r="H2"><v>2.5</v></c>"#,
        r#"<c r="J2" s="2"><v>46402</v></c>"#,
        r#"<autoFilter ref="A1:N2"/>"#,
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(!text.contains("<f>"));
}

#[test]
fn an_import_in_pieces_finds_parents_of_earlier_pieces_and_takes_no_foreign_numbers() {
    let mut w = World::new();
    w.project("PCS");
    w.issue("PCS", "Here already");
    let tasks: String = (1..=250)
        .map(|n| format!("T{n},Task,Task {n},E1\n"))
        .collect();
    let file = format!("Key,Type,Summary,Parent\n{tasks}E1,Epic,Harbour,\n");
    let piece = w.send("/PCS/import", json!({"csv": file}));
    assert_eq!(
        (&piece["created"], &piece["total"]),
        (&json!(200), &json!(251))
    );
    assert_eq!(piece["next"], json!({"from": 200, "first": 2}));
    for first in [0, 3, 900] {
        let body = json!({"csv": file, "from": 200, "first": first});
        assert_eq!(w.app.post("/PCS/import", &body).status, 404, "{first}");
    }
    let last = w.send("/PCS/import", json!({"csv": file, "from": 200, "first": 2}));
    assert_eq!(
        (&last["created"], &last["next"]),
        (&json!(51), &Value::Null)
    );
    assert_eq!(last["notes"], json!([]));
    assert_eq!(w.found("key = PCS-252 AND type = Epic").len(), 1);
    let late = w.found("parent = PCS-252 AND summary ~ \"Task 250\"");
    assert_eq!(late, ["PCS-251"]);
}
