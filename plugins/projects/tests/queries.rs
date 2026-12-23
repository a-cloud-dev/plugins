#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::serde_json::{Value, json};
use common::*;

fn patch(w: &mut World, id: i64, body: Value) {
    let response = w.app.patch(&format!("/issue/{id}"), &body);
    w.ok(response);
}

fn two_projects() -> (World, [i64; 2]) {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    w.member("WEB", BEN, "member");
    let bug = w.named("WEB", "types", "Bug");
    let a = w.send(
        "/WEB/issues",
        json!({"typeId": bug, "summary": "login page broken"}),
    );
    let a = a["id"].as_i64().unwrap();
    let b = w.issue("WEB", "write docs");
    w.issue("OPS", "rotate keys");
    patch(
        &mut w,
        a,
        json!({"assigneeId": "ben", "priority": 5, "labels": ["ui"], "dueDate": "2020-01-01"}),
    );
    let done = w.named("WEB", "statuses", "Done");
    w.send(&format!("/issue/{b}/move"), json!({"statusId": done}));
    (w, [a, b])
}

#[test]
fn the_query_language_filters_and_sorts() {
    let (mut w, _) = two_projects();
    w.act(BEN);
    assert_eq!(
        w.found(
            "project = WEB AND status != Done AND assignee = currentUser() ORDER BY priority DESC"
        ),
        ["WEB-1"]
    );
    assert!(w.found("project = OPS").is_empty());
    w.act(ANNA);
    for (query, expected) in [
        ("project = OPS", vec!["OPS-1"]),
        ("statusCategory = done", vec!["WEB-2"]),
        (
            "labels = ui or key = OPS-1 order by key asc",
            vec!["OPS-1", "WEB-1"],
        ),
        ("text ~ 'LOGIN' AND due < 2021-01-01", vec!["WEB-1"]),
        (
            "assignee is empty and project in (WEB) and type not in (Bug)",
            vec!["WEB-2"],
        ),
        ("priority >= high", vec!["WEB-1"]),
        ("assignee = Ben", vec!["WEB-1"]),
        (
            "resolution = unresolved order by key desc",
            vec!["WEB-1", "OPS-1"],
        ),
        ("not (project = WEB or project = nowhere)", vec!["OPS-1"]),
        (
            "project = WEB order by assignee asc, key asc",
            vec!["WEB-1", "WEB-2"],
        ),
        ("due is not empty", vec!["WEB-1"]),
        ("labels = UI and labels = ui", vec!["WEB-1"]),
        ("labels = ui and labels = api", vec![]),
        ("not labels = ui and project = WEB", vec!["WEB-2"]),
        ("labels is empty order by key", vec!["OPS-1", "WEB-2"]),
        ("due != 2020-01-01 order by key", vec!["OPS-1", "WEB-2"]),
        ("not due > 2019-01-01 order by key", vec!["OPS-1", "WEB-2"]),
        ("due >= 2020-01-01 and due <= 2020-01-01", vec!["WEB-1"]),
        ("due > 2020-01-01", vec![]),
        ("priority in (highest, lowest)", vec!["WEB-1"]),
        ("priority != highest order by key", vec!["OPS-1", "WEB-2"]),
        (
            "key in (WEB-2, OPS-1, WEB-99) order by key",
            vec!["OPS-1", "WEB-2"],
        ),
        ("resolution != unresolved", vec!["WEB-2"]),
        (
            "text ~ page and text ~ login and text ~ broken and text ~ gin",
            vec!["WEB-1"],
        ),
        (
            "text ~ login or text ~ rotate order by key",
            vec!["OPS-1", "WEB-1"],
        ),
        ("summary !~ login order by key", vec!["OPS-1", "WEB-2"]),
        ("sprint in (openSprints(), futureSprints())", vec![]),
        ("sprint is empty and sprint is not empty", vec![]),
        ("points > 1", vec![]),
    ] {
        assert_eq!(w.found(query), expected, "{query}");
    }
    assert_eq!(
        w.found("updated > -1d AND created >= startOfDay()").len(),
        3
    );
    assert_eq!(w.found("").len(), 3);
}

#[test]
fn the_query_language_is_not_an_injection_path() {
    let (mut w, _) = two_projects();
    w.act(BEN);
    for hostile in [
        "summary ~ \"'; DROP TABLE issue; --\"",
        "labels = \"x') OR 1=1 --\"",
        "status in ('a', 'b\\') OR (1=1')",
        "assignee = \"\\\" OR 1=1 --\"",
        "key = \"WEB-1' OR '1'='1\"",
        "text ~ '%_\\\\'",
    ] {
        assert!(w.found(hostile).is_empty(), "{hostile}");
    }
    let deep = format!("{}project = WEB{}", "(".repeat(40), ")".repeat(40));
    let long = format!("summary ~ {}", "a".repeat(5000));
    for broken in [
        "1=1; DROP TABLE issue",
        "project = WEB) OR (1=1",
        "UNION SELECT * FROM users",
        "status = Done garbage",
        "foo = bar",
        "created > yesterday",
        "project = WEB OR 1=1 --",
        &deep,
        &long,
    ] {
        let response = w.get(&format!("/search?q={}", encoded(broken)));
        assert_eq!(response.status, 422, "{broken}");
        assert!(response.json().is_ok(), "{broken}");
    }
    w.act(ANNA);
    assert_eq!(w.found("").len(), 3);
}

#[test]
fn a_query_with_too_many_alternatives_is_refused() {
    let mut w = World::new();
    let group = "(priority = 1 or points = 2)";
    let query = [group; 8].join(" and ");
    assert_eq!(w.get(&format!("/search?q={}", encoded(&query))).status, 422);
}

#[test]
fn quick_search_finds_keys_and_words() {
    let (mut w, _) = two_projects();
    let first = w.read("/quick?q=web-1");
    assert_eq!(first[0]["key"], "WEB-1");
    let keys = w.read("/quick?q=WEB-");
    let keys = keys.as_array().unwrap();
    assert!(!keys.is_empty());
    assert!(
        keys.iter()
            .all(|hit| hit["key"].as_str().unwrap().starts_with("WEB-"))
    );
}

#[test]
fn the_history_of_a_field_is_searched() {
    let (mut w, [a, b]) = two_projects();
    let review = w.named("WEB", "statuses", "In Review");
    w.send(&format!("/issue/{a}/move"), json!({"statusId": review}));
    for (query, expected) in [
        (
            "status was 'To Do' order by key",
            vec!["OPS-1", "WEB-1", "WEB-2"],
        ),
        ("status was 'in review'", vec!["WEB-1"]),
        ("status was not in (Done, 'In Review')", vec!["OPS-1"]),
        ("status was Done by anna", vec!["WEB-2"]),
        ("status was Done by ben", vec![]),
        ("status was Done before -1d", vec![]),
        ("status was Done during (-1d, now())", vec!["WEB-2"]),
        ("status changed order by key", vec!["WEB-1", "WEB-2"]),
        ("status changed from 'To Do' to Done", vec!["WEB-2"]),
        ("status changed to Done after startOfYear(+1)", vec![]),
        ("not status changed", vec!["OPS-1"]),
        (
            "assignee was empty order by key",
            vec!["OPS-1", "WEB-1", "WEB-2"],
        ),
        ("assignee changed to Ben", vec!["WEB-1"]),
        ("assignee was not ben order by key", vec!["OPS-1", "WEB-2"]),
        ("priority was highest", vec!["WEB-1"]),
        ("priority was medium and key = WEB-1", vec!["WEB-1"]),
        ("due changed", vec!["WEB-1"]),
    ] {
        assert_eq!(w.found(query), expected, "{query}");
    }
    w.act(BEN);
    assert_eq!(
        w.found("status was 'To Do' order by key"),
        ["WEB-1", "WEB-2"]
    );
    assert_eq!(w.found(&format!("key = WEB-{}", b - a + 1)), ["WEB-2"]);
}

#[test]
fn own_fields_are_compared_and_sorted() {
    let (mut w, [a, b]) = two_projects();
    let mut ids = Vec::new();
    for (name, kind) in [
        ("Team size", "number"),
        ("Berth", "text"),
        ("Launch", "date"),
        ("Tide", "multiselect"),
        ("Pilot", "user"),
    ] {
        let options = if kind == "multiselect" {
            json!(["High", "Low"])
        } else {
            json!([])
        };
        w.send(
            "/WEB/config",
            json!({"action": "addField", "name": name, "kind": kind, "options": options}),
        );
        ids.push(w.named("WEB", "fields", name).to_string());
    }
    patch(
        &mut w,
        a,
        json!({"values": {&ids[0]: 12, &ids[1]: "North pier", &ids[2]: "2027-03-01", &ids[3]: ["High"], &ids[4]: "ben"}}),
    );
    patch(
        &mut w,
        b,
        json!({"values": {&ids[0]: 3, &ids[1]: "South pier"}}),
    );
    for (query, expected) in [
        ("'Team size' > 3", vec!["WEB-1"]),
        ("'team size' <= 3", vec!["WEB-2"]),
        ("'Team size' = 12", vec!["WEB-1"]),
        ("Berth ~ pier order by 'Team size'", vec!["WEB-2", "WEB-1"]),
        ("Berth ~ pier order by Berth desc", vec!["WEB-2", "WEB-1"]),
        ("Berth = 'north pier'", vec!["WEB-1"]),
        ("Berth is empty", vec!["OPS-1"]),
        ("Launch >= 2027-01-01", vec!["WEB-1"]),
        ("Launch < 2027-03-01", vec![]),
        ("Tide in (high, low)", vec!["WEB-1"]),
        ("Tide != high order by key", vec!["OPS-1", "WEB-2"]),
        ("Pilot = Ben", vec!["WEB-1"]),
    ] {
        assert_eq!(w.found(query), expected, "{query}");
    }
    let path = format!("/search?q={}", encoded("Berth > 3"));
    assert_eq!(w.get(&path).status, 422);
    w.act(MIA);
    let path = format!("/search?q={}", encoded("Berth = x"));
    assert_eq!(w.get(&path).status, 422);
}

#[test]
fn functions_name_issues_versions_and_dates() {
    let (mut w, [a, b]) = two_projects();
    w.send(
        &format!("/issue/{a}/links"),
        json!({"issue": "WEB-2", "kind": "blocks"}),
    );
    w.put(&format!("/issue/{b}/vote"), json!({"voted": true}));
    let secret = json!({"body": doc("tidal gauge"), "audience": 3});
    w.send(
        &format!("/issue/{a}/comments"),
        json!({"body": doc("ask the pilot")}),
    );
    w.send(&format!("/issue/{a}/comments"), secret);
    for (query, expected) in [
        ("key in linkedIssues(WEB-1)", vec!["WEB-2"]),
        (
            "key in (votedIssues(), OPS-1) order by key",
            vec!["OPS-1", "WEB-2"],
        ),
        ("voter = currentUser()", vec!["WEB-2"]),
        ("comment ~ pilot", vec!["WEB-1"]),
        ("comment ~ gauge", vec![]),
        (
            "created >= startOfYear() and created <= endOfYear() and key = WEB-1",
            vec!["WEB-1"],
        ),
        ("created < startOfMonth(-1)", vec![]),
        ("created > endOfWeek(-1w) and key = WEB-1", vec!["WEB-1"]),
        ("fixVersion in unreleasedVersions()", vec![]),
    ] {
        assert_eq!(w.found(query), expected, "{query}");
    }
}

fn words(w: &mut World, address: &str) -> Value {
    match w.app.visit(acloud::http::Method::Get, address, &json!({})) {
        acloud::pages::Answer::Data(text) => acloud::serde_json::from_str(&text).unwrap(),
        other => panic!("not data: {other:?}"),
    }
}

#[test]
fn a_query_offers_the_words_of_the_projects_a_person_may_see() {
    let mut w = World::new();
    w.project("WEB");
    w.project("OPS");
    let id = w.issue("WEB", "One");
    let patch = json!({"labels": ["night"], "assigneeId": ANNA.0});
    w.app.patch(&format!("/issue/{id}"), &patch);
    let all = words(&mut w, "/words");
    assert_eq!(all["project"], json!(["OPS", "WEB"]));
    assert_eq!(all["labels"], json!(["night"]));
    assert_eq!(all["people"], json!(["Anna"]));
    let ops = words(&mut w, "/words?project=OPS");
    assert_eq!(ops["labels"], json!([]));
    w.act(MIA);
    let none = words(&mut w, "/words");
    assert_eq!(none["project"], json!([]));
    assert_eq!(none["labels"], json!([]));
    assert_eq!(none["status"], json!([]));
}

#[test]
fn a_list_of_people_may_hold_nobody() {
    let mut w = World::new();
    w.project("WEB");
    let id = w.issue("WEB", "One");
    w.issue("WEB", "Two");
    let done = w.issue("WEB", "Three");
    w.member("WEB", ("ben", "Ben"), "member");
    patch(&mut w, id, json!({"assigneeId": ANNA.0}));
    patch(&mut w, done, json!({"assigneeId": "ben"}));
    for (query, expected) in [
        ("assignee IN (Anna, EMPTY)", vec!["WEB-1", "WEB-2"]),
        ("assignee IN (currentUser(), EMPTY)", vec!["WEB-1", "WEB-2"]),
        ("assignee IN (EMPTY)", vec!["WEB-2"]),
        ("assignee NOT IN (EMPTY, Anna)", vec!["WEB-3"]),
    ] {
        assert_eq!(
            w.found(&format!("{query} ORDER BY key ASC")),
            expected,
            "{query}"
        );
    }
}
