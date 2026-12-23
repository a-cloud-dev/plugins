use acloud::serde_json::{Value, json};

use crate::common::*;

fn sent(w: &mut World, key: &str, file: &str, statuses: bool) -> Value {
    let body = json!({"csv": file, "statuses": statuses});
    let imported = w.send(&format!("/{key}/import"), body);
    assert_eq!(imported["failed"], json!([]), "{imported}");
    imported
}

fn rows(imported: &Value) -> Vec<u64> {
    let notes = imported["notes"].as_array().unwrap();
    notes
        .iter()
        .map(|note| note["row"].as_u64().unwrap())
        .collect()
}

fn board() -> String {
    json!({
        "name": "Harbour party",
        "members": [{"id": "m1", "fullName": "Ben", "username": "ben1"}],
        "lists": [
            {"id": "l1", "name": "Ideas", "closed": false},
            {"id": "l2", "name": "Tasting", "closed": false},
            {"id": "l3", "name": "Done", "closed": false},
            {"id": "l4", "name": "Old", "closed": true}
        ],
        "checklists": [{"idCard": "c1", "name": "Shopping", "checkItems": [
            {"name": "Lemons", "state": "complete"}, {"name": "Ice", "state": "incomplete"}]}],
        "cards": [
            {"id": "c2", "idList": "l3", "name": "Book the pier", "desc": "", "closed": false, "labels": [], "idMembers": []},
            {"id": "c1", "idList": "l2", "name": "Mix lemonade", "desc": "Not too sweet", "closed": false,
             "due": "2027-05-04T10:00:00.000Z", "idMembers": ["m1"],
             "labels": [{"name": "food and drink", "color": "green"}, {"name": "", "color": "red"}]},
            {"id": "c3", "idList": "l1", "name": "Thrown away", "closed": true},
            {"id": "c4", "idList": "l4", "name": "In a closed list", "closed": false}
        ]
    })
    .to_string()
}

#[test]
fn a_board_of_trello_brings_its_lists_as_statuses_and_columns() {
    let mut w = World::new();
    w.project("PTY");
    w.member("PTY", BEN, "member");
    let imported = sent(&mut w, "PTY", &board(), true);
    assert_eq!(imported["created"], 2);
    assert_eq!(rows(&imported), [0_u64; 0]);
    assert_eq!(
        w.found("status = Tasting AND assignee = ben AND labels = food-and-drink AND labels = red AND due = 2027-05-04"),
        ["PTY-1"]
    );
    assert_eq!(
        w.found("status = Done AND resolution IS NOT EMPTY"),
        ["PTY-2"]
    );
    assert_eq!(w.found("description ~ lemons").len(), 1);
    let config = w.config("PTY");
    let columns = config["columns"].as_array().unwrap();
    let names: Vec<&str> = columns
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(names[names.len() - 2..], ["Tasting", "Done"]);
    let again = sent(&mut w, "PTY", &board(), true);
    assert_eq!(again["created"], 2);
    assert_eq!(
        w.config("PTY")["columns"].as_array().unwrap().len(),
        names.len()
    );
}

#[test]
fn statuses_are_added_by_administrators_only_and_else_the_nearest_is_used() {
    let mut w = World::new();
    w.project("PTY");
    w.member("PTY", BEN, "member");
    let imported = sent(&mut w, "PTY", &board(), false);
    assert_eq!(rows(&imported), [1]);
    assert_eq!(w.found("status = \"To Do\""), ["PTY-1"]);
    w.act(BEN);
    let body = json!({"csv": board(), "statuses": true});
    assert_eq!(w.app.post("/PTY/import", &body).status, 403);
}

#[test]
fn issues_of_github_keep_state_labels_and_parents() {
    let mut w = World::new();
    w.project("GIT");
    let file = json!([
        {"number": 12, "title": "Ferry map", "body": "Show **all** piers", "state": "OPEN", "labels": [{"name": "good first issue"}], "assignees": []},
        {"number": 14, "title": "Zoom", "body": "", "state": "closed", "labels": ["map"], "parent": {"number": 12}},
        {"number": 15, "title": "A change", "state": "open", "pull_request": {"url": "x"}}
    ]);
    let imported = sent(&mut w, "GIT", &file.to_string(), false);
    assert_eq!((&imported["created"], rows(&imported)), (&json!(2), vec![]));
    assert_eq!(w.found("labels = good-first-issue"), ["GIT-1"]);
    assert_eq!(w.found("parent = GIT-1 AND status = Done"), ["GIT-2"]);
    let wrong = json!({"csv": "{\"name\": \"something\"}"});
    assert_eq!(w.app.post("/GIT/import", &wrong).status, 422);
}

#[test]
fn files_of_gitlab_linear_and_asana_fit_as_they_are() {
    let mut w = World::new();
    w.project("ALL");
    w.member("ALL", BEN, "member");
    let gitlab = "ID,IID,Title,Description,Type,URL,State,Milestone,Labels,Author,Author Username,Assignee,Assignee Username,Due Date,Start Date,Parent ID,Weight\n\
        901,1,Buoy lights,Text,Issue,https://git.example,Closed,,\"needs review,sea\",Mia,mia,Ben,ben1,2027-03-02,2027-03-01,,3\n\
        902,2,Night test,,Incident,https://git.example,Open,,,Mia,mia,,,,,901,\n";
    assert_eq!(rows(&sent(&mut w, "ALL", gitlab, false)), [3]);
    assert_eq!(w.found("status = Done AND labels = needs-review AND points = 3 AND due = 2027-03-02 AND assignee = ben"), ["ALL-1"]);
    assert_eq!(w.found("parent = ALL-1"), ["ALL-2"]);
    let linear = "ID,Team,Title,Description,Status,Estimate,Priority,Assignee,Labels,Due Date,Parent issue\n\
        SEA-1,Sea,Winch,,Backlog,5,Urgent,,tools,Tue Mar 02 2027,\n\
        SEA-2,Sea,Rope,,In Progress,,No priority,,,,SEA-1\n";
    assert_eq!(rows(&sent(&mut w, "ALL", linear, false)), [2, 2]);
    assert_eq!(w.found("priority = highest AND points = 5"), ["ALL-3"]);
    assert_eq!(
        w.found("parent = ALL-3 AND status = \"In Progress\""),
        ["ALL-4"]
    );
    let asana = "Task ID,Created At,Completed At,Name,Section/Column,Assignee,Due Date,Tags,Notes,Parent task\n\
        77,2027-01-01,2027-01-09,Paint the hull,,ben,2027-01-08,\"dry dock,hull\",Blue,\n\
        78,2027-01-01,,Sand it first,,,,,,Paint the hull\n";
    assert_eq!(rows(&sent(&mut w, "ALL", asana, false)), [0_u64; 0]);
    assert_eq!(w.found("status = Done AND labels = dry-dock"), ["ALL-5"]);
    assert_eq!(w.found("parent = ALL-5"), ["ALL-6"]);
}
