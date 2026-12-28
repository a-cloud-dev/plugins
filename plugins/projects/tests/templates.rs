use crate::common::{World, keys};
use acloud::serde_json::{Value, json};

fn names(list: &Value) -> Vec<&str> {
    let list = list.as_array().into_iter().flatten();
    list.filter_map(|e| e["name"].as_str()).collect()
}

#[test]
fn a_project_starts_with_the_types_and_statuses_of_its_template() {
    let mut w = World::new();
    let made = w.send(
        "/",
        json!({"key": "FIX", "name": "Faults", "kind": "bugs", "examples": true}),
    );
    assert_eq!(made["kind"], "kanban");
    let config = w.config("FIX");
    assert_eq!(names(&config["types"]), ["Bug", "Task", "Subtask"]);
    assert_eq!(
        names(&config["statuses"]),
        ["Reported", "Confirmed", "In Progress", "In Test", "Done"]
    );
    assert_eq!(config["types"][0]["layout"]["template"]["type"], "doc");
    assert_eq!(config["types"][1]["layout"], Value::Null);
    w.issue("FIX", "The lamp flickers");
    w.send(
        "/",
        json!({"key": "TODO", "name": "Chores", "kind": "tasks"}),
    );
    let config = w.config("TODO");
    assert_eq!(names(&config["types"]), ["Task", "Subtask"]);
    assert_eq!(config["statuses"].as_array().unwrap().len(), 3);
    let wrong = json!({"key": "BAD", "name": "Bad", "kind": "weather"});
    assert_eq!(w.app.post("/", &wrong).status, 422);
}

#[test]
fn many_issues_go_to_the_top_or_the_bottom_and_keep_their_order() {
    let mut w = World::new();
    w.project("RNK");
    let ids: Vec<i64> = (1..=5)
        .map(|n| w.issue("RNK", &format!("Issue {n}")))
        .collect();
    let order = |w: &mut World| keys(&w.read("/RNK/backlog")["issues"]);
    w.send(
        "/issue/bulk",
        json!({"ids": [ids[2], ids[4]], "place": "top"}),
    );
    assert_eq!(order(&mut w), ["RNK-3", "RNK-5", "RNK-1", "RNK-2", "RNK-4"]);
    w.send(
        "/issue/bulk",
        json!({"ids": [ids[2], ids[0]], "place": "bottom"}),
    );
    assert_eq!(order(&mut w), ["RNK-5", "RNK-2", "RNK-4", "RNK-3", "RNK-1"]);
    w.act(crate::common::BEN);
    let refused = w.send("/issue/bulk", json!({"ids": [ids[0]], "place": "top"}));
    assert_eq!(refused["failed"], 1);
}

#[test]
fn every_template_the_page_offers_makes_a_project_that_works() {
    let mut w = World::new();
    let page = include_str!("../page/kinds.ts");
    let listed = page.split_once("\n}").unwrap().0;
    let kinds: Vec<&str> = listed.split('\'').skip(1).step_by(2).collect();
    assert_eq!(kinds.len(), 73);
    for (at, kind) in kinds.iter().enumerate() {
        let key = format!("KEY{at}");
        let body = json!({"key": key, "name": kind, "kind": kind, "examples": true});
        w.send("/", body);
        let config = w.config(&key);
        let categories: Vec<&str> = config["statuses"]
            .as_array()
            .unwrap()
            .iter()
            .map(|status| status["category"].as_str().unwrap())
            .collect();
        assert_eq!(categories.first(), Some(&"todo"), "{kind}");
        assert_eq!(categories.last(), Some(&"done"), "{kind}");
        let types = config["types"].as_array().unwrap();
        assert!(types.iter().any(|entry| entry["level"] == 2), "{kind}");
        let found = w.found(&format!("project = {key} AND labels = example"));
        assert!(found.len() >= 3, "{kind}: {found:?}");
    }
    let at = kinds.iter().position(|kind| *kind == "travel").unwrap();
    for (name, number) in [("Trip", 1), ("Booking", 2), ("Task", 3)] {
        let found = w.found(&format!("project = KEY{at} AND type = {name}"));
        assert_eq!(found, [format!("KEY{at}-{number}")]);
    }
}

#[test]
fn a_new_project_speaks_the_language_of_the_page_that_made_it() {
    let mut w = World::new();
    for (key, kind) in [("JOB", "hiring"), ("SHIP", "scrum")] {
        let body =
            json!({"key": key, "name": "Neu", "kind": kind, "examples": true, "language": "de"});
        w.send("/", body);
        let found = w.found(&format!("project = {key} AND labels = beispiel"));
        assert!(found.len() >= 3, "{found:?}");
    }
    let config = w.config("JOB");
    assert_eq!(
        names(&config["types"]),
        ["Bewerbung", "Aufgabe", "Teilaufgabe"]
    );
    assert_eq!(config["statuses"][5]["name"], "Abgesagt");
}

#[test]
fn a_german_project_has_german_columns_and_types() {
    let mut w = World::new();
    let work = ["Offen", "In Arbeit", "Prüfung", "Erledigt"];
    let kinds = ["Epic", "Story", "Aufgabe", "Fehler", "Teilaufgabe"];
    let faults = ["Gemeldet", "Bestätigt", "In Arbeit", "Im Test", "Erledigt"];
    let wanted: [(&str, &[&str], &[&str]); 4] = [
        ("kanban", &work, &kinds),
        ("scrum", &work, &kinds),
        ("bugs", &faults, &["Fehler", "Aufgabe", "Teilaufgabe"]),
        (
            "tasks",
            &["Offen", "In Arbeit", "Erledigt"],
            &["Aufgabe", "Teilaufgabe"],
        ),
    ];
    for (kind, statuses, types) in wanted {
        let key = kind.to_uppercase();
        let body =
            json!({"key": key, "name": "Neu", "kind": kind, "examples": true, "language": "de"});
        w.send("/", body);
        let config = w.config(&key);
        assert_eq!(names(&config["statuses"]), statuses, "{kind}");
        assert_eq!(names(&config["columns"]), statuses, "{kind}");
        assert_eq!(names(&config["types"]), types, "{kind}");
    }
}
