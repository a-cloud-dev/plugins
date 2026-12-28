use crate::common::*;
use acloud::serde_json::json;

const OPEN: &str = "status = 'To Do' order by key";

fn german(w: &mut World, key: &str) {
    let body = json!({"key": key, "name": key, "kind": "kanban", "language": "de"});
    w.send("/", body);
}

fn task(w: &mut World, key: &str, summary: &str) -> i64 {
    let kind = w.named(key, "types", "Aufgabe");
    let body = json!({"typeId": kind, "summary": summary});
    let made = w.send(&format!("/{key}/issues"), body);
    made["id"].as_i64().unwrap()
}

fn put(w: &mut World, key: &str, issue: i64, status: &str) {
    let to = w.named(key, "statuses", status);
    w.send(&format!("/issue/{issue}/move"), json!({"statusId": to}));
}

fn harbour() -> World {
    let mut w = World::new();
    w.project("WEB");
    german(&mut w, "HAF");
    w.issue("WEB", "Post the timetable");
    task(&mut w, "HAF", "Fahrplan aushängen");
    let begun = task(&mut w, "HAF", "Steg streichen");
    put(&mut w, "HAF", begun, "In Arbeit");
    w
}

#[test]
fn a_status_word_also_finds_its_pair_in_the_other_language() {
    let mut w = harbour();
    let both = ["HAF-1", "WEB-1"];
    for (query, expected) in [
        (OPEN, both.to_vec()),
        ("status = Offen order by key", both.to_vec()),
        ("status in (todo) order by key", both.to_vec()),
        ("status = 'in progress'", vec!["HAF-2"]),
        ("status != 'To Do'", vec!["HAF-2"]),
        ("status not in ('To Do', 'In Progress')", vec![]),
        ("status = Open", vec![]),
        ("status was 'In Progress'", vec!["HAF-2"]),
        (
            "status was 'To Do' order by key",
            vec!["HAF-1", "HAF-2", "WEB-1"],
        ),
        ("status was not 'In Progress' order by key", both.to_vec()),
        (
            "status was 'To Do' during (-1d, now()) order by key",
            vec!["HAF-1", "HAF-2", "WEB-1"],
        ),
        (
            "status changed from 'To Do' to 'In Progress'",
            vec!["HAF-2"],
        ),
        ("status changed to 'To Do'", vec![]),
    ] {
        assert_eq!(w.found(query), expected, "{query}");
    }
}

#[test]
fn a_project_with_both_names_keeps_them_apart() {
    let mut w = harbour();
    let more = json!({"action": "addStatus", "name": "Offen", "category": "todo"});
    w.send("/WEB/config", more);
    let to = w.named("WEB", "statuses", "Offen");
    let step = json!({"action": "addTransition", "name": "Ask", "toStatusId": to});
    w.send("/WEB/config", step);
    let apart = w.issue("WEB", "Ask the captain");
    put(&mut w, "WEB", apart, "Offen");
    assert_eq!(w.found(OPEN), ["HAF-1", "WEB-1"]);
    assert_eq!(w.found("status = Offen order by key"), ["HAF-1", "WEB-2"]);
    assert_eq!(w.found("status = todo order by key"), ["HAF-1", "WEB-1"]);
    let changed = "status changed to Offen";
    assert_eq!(w.found(changed), ["WEB-2"]);
    assert_eq!(w.found("status changed to 'To Do'"), Vec::<String>::new());
}

#[test]
fn a_pair_shows_nobody_an_issue_that_was_hidden_before() {
    let mut w = harbour();
    german(&mut w, "GEH");
    task(&mut w, "GEH", "Geheim");
    w.member("WEB", BEN, "member");
    w.member("HAF", BEN, "member");
    let level = json!({"name": "Leitung", "people": ["anna"]});
    w.send(
        "/HAF/config",
        json!({"action": "setSecurity", "level": level}),
    );
    let closed = w.named("HAF", "security", "Leitung");
    let hidden = task(&mut w, "HAF", "Gehälter");
    w.app
        .patch(&format!("/issue/{hidden}"), &json!({"securityId": closed}));
    assert_eq!(w.found(OPEN), ["GEH-1", "HAF-1", "HAF-3", "WEB-1"]);

    w.act(BEN);
    let seen = w.found("order by key");
    for query in [
        OPEN,
        "status was 'To Do' order by key",
        "status != Done order by key",
    ] {
        let found = w.found(query);
        assert!(
            found.iter().all(|key| seen.contains(key)),
            "{query}: {found:?}"
        );
        assert!(!found.contains(&"HAF-3".to_owned()), "{query}");
        assert!(!found.contains(&"GEH-1".to_owned()), "{query}");
    }
    assert_eq!(w.found(OPEN), ["HAF-1", "WEB-1"]);
}
