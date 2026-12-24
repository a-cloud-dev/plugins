use crate::common::*;
use acloud::serde_json::{Value, json};

fn patched(w: &mut World, id: i64, body: Value) -> u16 {
    w.app.patch(&format!("/issue/{id}"), &body).status
}

fn version(w: &mut World, key: &str, name: &str) -> i64 {
    let body = json!({"action": "addVersion", "name": name});
    assert_eq!(w.app.post(&format!("/{key}/config"), &body).status, 200);
    w.named(key, "versions", name)
}

#[test]
fn a_bug_names_the_versions_it_was_found_in_apart_from_the_one_that_repairs_it() {
    let mut w = World::new();
    w.project("BUG");
    w.project("OTH");
    let one = version(&mut w, "BUG", "1.0");
    let two = version(&mut w, "BUG", "1.1");
    let there = version(&mut w, "OTH", "1.0");
    let id = w.issue("BUG", "Tide table is empty");
    w.issue("BUG", "Something else");
    let body = json!({"affectedIds": [one, there], "versionIds": [two]});
    assert_eq!(patched(&mut w, id, body), 200);
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["affectedIds"], json!([one]));
    assert_eq!(detail["versionIds"], json!([two]));
    let told = detail["activity"].to_string();
    assert!(told.contains("affectedVersions"), "{told}");
    assert_eq!(w.found("affectedVersion = \"1.0\""), ["BUG-1"]);
    assert_eq!(w.found("affectedVersion = \"1.1\""), Vec::<String>::new());
    assert_eq!(w.found("affectedVersion != \"1.0\""), ["BUG-2"]);
    assert_eq!(w.found("affectedVersion is empty"), ["BUG-2"]);
    assert_eq!(
        w.found("affectedVersion in unreleasedVersions()"),
        ["BUG-1"]
    );
}

#[test]
fn affected_versions_go_along_when_an_issue_is_copied_or_moved() {
    let mut w = World::new();
    w.project("BUG");
    w.project("OTH");
    let one = version(&mut w, "BUG", "1.0");
    let there = version(&mut w, "OTH", "1.0");
    let id = w.issue("BUG", "Tide table is empty");
    assert_eq!(patched(&mut w, id, json!({"affectedIds": [one]})), 200);
    let copy = w.send(&format!("/issue/{id}/copy"), json!({"summary": "Again"}));
    assert!(copy.is_object(), "{copy}");
    assert_eq!(w.found("affectedVersion = \"1.0\"").len(), 2);
    let moved = w.send(&format!("/issue/{id}/project"), json!({"project": "OTH"}));
    assert!(moved.is_object(), "{moved}");
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["affectedIds"], json!([there]));
    let drop = json!({"action": "deleteVersion", "id": there});
    assert_eq!(w.app.post("/OTH/config", &drop).status, 200);
    let detail = w.read(&format!("/issue/{id}"));
    assert_eq!(detail["affectedIds"], json!([]));
}

#[test]
fn a_finished_issue_says_how_it_ended_and_keeps_that_among_finished_statuses() {
    let mut w = World::new();
    w.project("END");
    let id = w.issue("END", "Same as another");
    let body = json!({"resolution": "Duplicate"});
    assert_eq!(patched(&mut w, id, body.clone()), 422);
    let done = w.named("END", "statuses", "Done");
    let todo = w.named("END", "statuses", "To Do");
    let more = json!({"action": "addStatus", "name": "Closed", "category": "done"});
    assert_eq!(w.app.post("/END/config", &more).status, 200);
    let closed = w.named("END", "statuses", "Closed");
    let step = json!({"action": "addTransition", "name": "Close", "fromStatusId": done, "toStatusId": closed});
    assert_eq!(w.app.post("/END/config", &step).status, 200);
    let step = json!({"action": "addTransition", "name": "Again", "fromStatusId": closed, "toStatusId": todo});
    assert_eq!(w.app.post("/END/config", &step).status, 200);
    let to = format!("/issue/{id}/move");
    assert_eq!(w.send(&to, json!({"statusId": done}))["resolution"], "Done");
    assert_eq!(patched(&mut w, id, body), 200);
    assert_eq!(patched(&mut w, id, json!({"resolution": "Whatever"})), 422);
    assert_eq!(w.found("resolution = duplicate"), ["END-1"]);
    let moved = w.send(&to, json!({"statusId": closed}));
    assert_eq!(moved["resolution"], "Duplicate");
    let again = w.send(&to, json!({"statusId": todo}));
    assert_eq!(again["resolution"], Value::Null);
    assert_eq!(w.send(&to, json!({"statusId": done}))["resolution"], "Done");
}

#[test]
fn a_file_of_jira_brings_affected_versions_and_resolutions() {
    let mut w = World::new();
    w.project("NEW");
    let file = "Summary,Issue Type,Status,Resolution,Resolved,Fix versions,Affects versions,Affects versions\n\
        Twice,Task,Done,Duplicate,2026-03-12,2.0,1.0,1.1\n\
        Dropped,Task,Done,Won't Do,2026-03-12,,1.0,\n\
        Own,Task,Done,Handed over,2026-03-12,,,\n\
        Open,Task,To Do,Unresolved,,,2.0,\n";
    let imported = w.send("/NEW/import", json!({"csv": file, "statuses": true}));
    assert_eq!(imported["created"], 4, "{imported}");
    assert_eq!(w.config("NEW")["versions"].as_array().unwrap().len(), 3);
    assert_eq!(w.found("affectedVersion = \"1.0\"").len(), 2);
    assert_eq!(w.found("affectedVersion = \"1.1\"").len(), 1);
    assert_eq!(w.found("fixVersion = \"2.0\"").len(), 1);
    assert_eq!(w.found("resolution = \"Won't do\"").len(), 1);
    assert_eq!(w.found("resolution = \"Handed over\"").len(), 1);
    assert_eq!(w.found("resolution = Unresolved").len(), 1);
}

#[test]
fn many_issues_are_closed_as_duplicates_in_one_go() {
    let mut w = World::new();
    w.project("END");
    let one = version(&mut w, "END", "1.0");
    let ids = [w.issue("END", "One"), w.issue("END", "Two")];
    let done = w.named("END", "statuses", "Done");
    let patch = json!({"resolution": "Duplicate", "affectedIds": [one]});
    let open = w.send("/issue/bulk", json!({"ids": ids, "patch": patch}));
    assert_eq!(open["failed"], 2);
    assert!(
        open["reason"]
            .as_str()
            .is_some_and(|reason| !reason.is_empty())
    );
    assert!(w.found("affectedVersion = \"1.0\"").is_empty());
    let body = json!({"ids": ids, "statusId": done, "patch": patch});
    assert_eq!(w.send("/issue/bulk", body)["changed"], 2);
    let query = "resolution = Duplicate AND affectedVersion = \"1.0\"";
    assert_eq!(w.found(query).len(), 2);
}
