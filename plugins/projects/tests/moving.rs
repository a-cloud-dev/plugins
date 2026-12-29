use acloud::serde_json::{Value, json};

use crate::common::*;

const HEAD: &str = "Summary,Issue key,Issue id,Issue Type,Status,Priority,Assignee,Assignee Id,Reporter,Reporter Id,Created,Updated,Resolved,Fix versions,Fix versions,Components,Original estimate,Remaining Estimate,Log Work,Log Work,Sprint,Sprint,Description,Inward issue link (Blocks),Outward issue link (Blocks),Outward issue link (Relates),Custom field (Story Points),Custom field (Berth),Custom field (Rank),Comment,Parent\n";

fn file() -> String {
    let rows = [
        "Harbour,SEA-3,1003,Epic,In Progress,Medium,,,Ben,acc-ben,01/Mar/26 9:00 AM,02/Mar/26 9:00 AM,,,,,,,,,,,,,,,,,0|a,,",
        "Paint the pier,SEA-7,1007,Task,Done,Critical,Ben,acc-ben,Ben,acc-ben,02/Mar/26 9:00 AM,20/Mar/26 9:00 AM,12/Mar/26 4:30 PM,1.0,1.1,Quay,7200,0,first coat; blue;10/Mar/26 9:00 AM;acc-ben;3600,11/Mar/26 9:00 AM;acc-zoe;1800,Sprint A,,\"h2. How\n* {{brush}}\n* *two* coats\",,SEA-12,ABC-1,5,North,0|b,12/Mar/26 4:00 PM;acc-ben;Looks _good_,1003",
        "Open the pier,SEA-12,1012,Spike,Waiting,High,Zoe,acc-zoe,Zoe,acc-zoe,03/Mar/26 9:00 AM,04/Mar/26 9:00 AM,,,,Quay,,,,,Sprint A,Sprint B,,SEA-7,,SEA-7,3,South,0|c,,1003",
    ];
    format!("{HEAD}{}\n", rows.join("\n"))
}

fn moved(w: &mut World, key: &str, statuses: bool) -> Value {
    let imported = w.send(
        &format!("/{key}/import"),
        json!({"csv": file(), "statuses": statuses, "columns": [{"title": "Custom field (Berth)", "field": "own"}]}),
    );
    assert_eq!(imported["failed"], json!([]), "{imported}");
    assert_eq!(imported["created"], 3);
    imported
}

#[test]
fn people_with_other_names_are_told_apart_by_hand() {
    let mut w = World::new();
    w.project("NEW");
    let body = json!({"csv": file(), "people": [{"name": "Zoe", "id": ANNA.0}]});
    let told = messages(&w.send("/NEW/import", body));
    assert!(
        told.contains("“Ben” is not") && !told.contains("Zoe"),
        "{told}"
    );
    assert_eq!(w.found("assignee = anna"), ["NEW-12"]);
    let body = json!({"csv": file(), "people": [{"name": "Zoe", "id": BEN.0}]});
    assert_eq!(w.app.post("/NEW/import", &body).status, 422);
}

fn messages(imported: &Value) -> String {
    imported["notes"].to_string()
}

#[test]
fn a_project_of_jira_moves_with_its_numbers_dates_sprints_and_times() {
    let mut w = World::new();
    w.send("/", json!({"key": "NEW", "name": "New", "kind": "scrum"}));
    w.member("NEW", BEN, "member");
    let told = messages(&moved(&mut w, "NEW", true));
    assert!(told.contains("ABC-1") && told.contains("Zoe"), "{told}");
    assert_eq!(told.matches("message").count(), 3, "{told}");
    assert!(told.contains("ABC-1"));
    assert_eq!(w.found("parent = NEW-3").len(), 2);
    assert_eq!(
        w.found("component = Quay AND fixVersion = \"1.1\" AND priority = highest AND reporter = ben AND created = 2026-03-02 AND resolved = 2026-03-12"),
        ["NEW-7"]
    );
    assert_eq!(w.found("type = Spike AND status = Waiting"), ["NEW-12"]);
    assert_eq!(
        w.found("Berth = South AND sprint = \"Sprint B\""),
        ["NEW-12"]
    );
    let open: Vec<Value> = w.config("NEW")["sprints"].as_array().unwrap().clone();
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["name"], "Sprint B");
    let next = w.issue("NEW", "Next");
    assert_eq!(w.read(&format!("/issue/{next}"))["issue"]["key"], "NEW-13");
}

#[test]
fn an_issue_of_jira_brings_its_text_links_comments_and_logged_time() {
    let mut w = World::new();
    w.project("NEW");
    w.member("NEW", BEN, "member");
    moved(&mut w, "NEW", true);
    let shown = w.read("/NEW/issues/NEW-7");
    assert_eq!(shown["originalEstimate"], 120);
    assert_eq!(shown["remainingEstimate"], 0);
    assert_eq!(shown["links"][0]["other"], "NEW-12");
    assert_eq!(shown["links"].as_array().unwrap().len(), 2);
    let work = shown["worklogs"].as_array().unwrap();
    let notes: Vec<&str> = work
        .iter()
        .map(|one| one["note"].as_str().unwrap())
        .collect();
    assert!(
        notes.contains(&"first coat; blue") && notes.contains(&"Zoe"),
        "{notes:?}"
    );
    assert_eq!(
        shown["comments"][0]["bodyText"],
        "Ben, 2026-03-12\nLooks good"
    );
    assert_eq!(shown["description"]["content"][0]["type"], "heading");
}

#[test]
fn numbers_are_kept_only_where_they_are_free_and_members_add_nothing() {
    let mut w = World::new();
    w.project("SEA");
    w.issue("SEA", "Here before");
    moved(&mut w, "SEA", true);
    assert_eq!(w.found("summary ~ pier"), ["SEA-7", "SEA-12"]);
    let again = w.send("/SEA/import", json!({"csv": file(), "statuses": true}));
    assert_eq!((&again["created"], &again["known"]), (&json!(0), &json!(3)));
    w.project("OFF");
    w.member("OFF", BEN, "member");
    w.issue("OFF", "Here before");
    w.act(BEN);
    let told = messages(&moved(&mut w, "OFF", false));
    for name in ["Quay", "1.1", "Sprint", "Berth", "Spike"] {
        assert!(told.contains(name), "{name}: {told}");
    }
    assert_eq!(
        w.found("project = OFF AND summary ~ pier"),
        ["OFF-3", "OFF-4"]
    );
    let shown = w.read("/OFF/issues/OFF-3");
    let work = shown["worklogs"].as_array().unwrap();
    assert!(work.iter().all(|one| one["userId"] == BEN.0), "{work:?}");
}

#[test]
fn reports_know_the_sprints_and_days_of_before() {
    let mut w = World::new();
    w.send("/", json!({"key": "NEW", "name": "New", "kind": "scrum"}));
    moved(&mut w, "NEW", true);
    let report = w.read("/NEW/reports?kind=velocity");
    assert_eq!(report["velocity"][0]["sprint"], "Sprint A", "{report}");
    assert_eq!(report["velocity"][0]["committed"], 8.0);
    assert_eq!(report["velocity"][0]["completed"], 5.0);
}
