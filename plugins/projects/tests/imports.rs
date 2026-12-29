use acloud::http::Method;
use acloud::pages::Answer;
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
        "actions": [
            {"type": "commentCard", "date": "2026-11-03T09:00:00.000Z", "memberCreator": {"fullName": "Mia Berg"}, "data": {"card": {"id": "c1"}, "text": "**More** ice; please"}},
            {"type": "commentCard", "date": "2026-11-01T09:00:00.000Z", "memberCreator": {"fullName": "Ben"}, "data": {"card": {"id": "c1"}, "text": "First try"}},
            {"type": "updateCard", "date": "2026-11-01T09:00:00.000Z", "data": {"card": {"id": "c1"}}}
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
    assert_eq!(rows(&sent(&mut w, "ALL", linear, false)), [0, 2, 2]);
    assert_eq!(w.found("priority = highest AND points = 5"), ["ALL-3"]);
    assert_eq!(
        w.found("parent = ALL-3 AND status = \"In Progress\""),
        ["ALL-4"]
    );
    let asana = "Task ID,Created At,Completed At,Name,Section/Column,Assignee,Due Date,Tags,Notes,Parent task\n\
        77,2026-01-01,2026-01-09,Paint the hull,,ben,2027-01-08,\"dry dock,hull\",Blue,\n\
        78,2026-01-01,,Sand it first,,,,,,Paint the hull\n";
    assert_eq!(rows(&sent(&mut w, "ALL", asana, false)), [0_u64; 0]);
    assert_eq!(w.found("status = Done AND labels = dry-dock"), ["ALL-5"]);
    assert_eq!(w.found("parent = ALL-5"), ["ALL-6"]);
}

fn comments(w: &mut World, issue: &str) -> Vec<(String, String, i64)> {
    let project = issue.split('-').next().unwrap();
    let shown = w.read(&format!("/{project}/issues/{issue}"));
    let held = shown["comments"].as_array().unwrap();
    let text = |body: &Value| {
        let blocks = body["content"].as_array().unwrap().iter();
        let words = blocks.flat_map(|block| block["content"].as_array().unwrap());
        words
            .map(|word| word["text"].as_str().unwrap())
            .collect::<Vec<_>>()
            .join("|")
    };
    held.iter()
        .map(|one| {
            let author = one["authorId"].as_str().unwrap().to_owned();
            (
                author,
                text(&one["body"]),
                one["createdAt"].as_i64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn comments_come_along_with_their_day_and_the_name_of_who_wrote_them() {
    let mut w = World::new();
    w.project("PTY");
    sent(&mut w, "PTY", &board(), true);
    let told = comments(&mut w, "PTY-1");
    assert_eq!(told[0].1, "Ben, 2026-11-01|First try");
    assert_eq!(told[1].1, "Mia Berg, 2026-11-03|More| ice; please");
    assert!(told[0].2 < told[1].2);
    assert_eq!(told[0].0, ANNA.0);
    let jira = "Summary,Comment,Comment\n\
        Pier,24/Dec/25 10:00 AM;5b10ac8d82e05b22cc7d4ef5;Done; I think,Just a word\n";
    sent(&mut w, "PTY", jira, false);
    let told = comments(&mut w, "PTY-3");
    let words: Vec<&str> = told.iter().map(|one| one.1.as_str()).collect();
    assert_eq!(words, ["2025-12-24|Done; I think", "Just a word"]);
}

#[test]
fn columns_with_other_names_are_chosen_by_hand() {
    let mut w = World::new();
    w.project("OWN");
    let file = "Was;Wer;Zustand;Priorität\nAnker putzen;Anna;Done;high\n";
    let body = |columns: Value| json!({"csv": file, "columns": columns});
    assert_eq!(w.app.post("/OWN/import", &body(json!([]))).status, 422);
    let wrong = json!([{"title": "Was", "field": "colour"}]);
    assert_eq!(w.app.post("/OWN/import", &body(wrong)).status, 422);
    let right = json!([
        {"title": "Was", "field": "summary"},
        {"title": "Zustand", "field": "status"},
        {"title": "Priorität", "field": ""}
    ]);
    let imported = w.send("/OWN/import", body(right));
    assert_eq!(imported["created"], 1);
    assert_eq!(
        w.found("summary ~ anker AND status = Done AND priority = medium"),
        ["OWN-1"]
    );
    let german = "Zusammenfassung,Vorgangstyp,Beschreibung,Stichwörter,Fälligkeitsdatum\nSteg,Epic,Holz,\"nass, alt\",2027-04-01\n";
    sent(&mut w, "OWN", german, false);
    assert_eq!(
        w.found("type = Epic AND labels = nass AND due = 2027-04-01"),
        ["OWN-2"]
    );
}

#[test]
fn the_title_is_found_under_its_old_and_its_new_name_in_both_languages() {
    let mut w = World::new();
    w.project("OWN");
    for name in ["Summary", "Zusammenfassung", "Title", "Titel"] {
        let file = format!("{name},Description\nAnchor {name},Iron\n");
        sent(&mut w, "OWN", &file, false);
        assert_eq!(w.found(&format!("summary ~ {name}")).len(), 1, "{name}");
    }
}

#[test]
fn an_exported_list_comes_back_with_the_same_labels() {
    let mut w = World::new();
    w.project("OWN");
    let id = w.issue("OWN", "Rope");
    let labelled = json!({"labels": ["old", "wet"]});
    let patched = w.app.patch(&format!("/issue/{id}"), &labelled);
    w.ok(patched);
    let file = w.get("/export?q=project%20%3D%20OWN").body;
    w.project("NEW");
    sent(&mut w, "NEW", &String::from_utf8(file).unwrap(), false);
    let found = w.found("labels = old AND labels = wet AND project = NEW");
    assert_eq!(found, ["NEW-1"]);
}

#[test]
fn english_statuses_find_their_german_columns() {
    let mut w = World::new();
    let body = json!({"key": "HAFEN", "name": "Hafen", "kind": "kanban", "language": "de"});
    w.send("/", body);
    let csv = "Title,Type,Status\nLamp,Bug,To Do\nRail,Task,In Progress\nRope,Task,In Review\nMap,Story,Done\n";
    w.send("/HAFEN/import", json!({"csv": csv, "statuses": true}));
    let config = w.config("HAFEN");
    assert_eq!(config["statuses"].as_array().unwrap().len(), 4);
    for (name, key) in [
        ("Offen", 1),
        ("In Arbeit", 2),
        ("Prüfung", 3),
        ("Erledigt", 4),
    ] {
        let found = w.found(&format!("status = \"{name}\""));
        assert_eq!(found, [format!("HAFEN-{key}")], "{name}");
    }
    assert_eq!(w.found("type = Fehler"), ["HAFEN-1"]);
}

#[test]
fn the_summary_tells_imported_changes_in_the_order_of_time() {
    let mut w = World::new();
    w.project("OLD");
    let file = "Summary,Created\nLater,2026-10-02\nEarlier,2026-10-01\n";
    sent(&mut w, "OLD", file, false);
    let Answer::Page(screen) = w.app.visit(Method::Get, "/OLD/summary", &json!({})) else {
        panic!("not a page");
    };
    let shown: Value = acloud::serde_json::from_str(&screen.props).unwrap();
    let told: Vec<&Value> = shown["overview"]["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| &entry["summary"])
        .collect();
    assert_eq!(told, ["Later", "Earlier"]);
}
