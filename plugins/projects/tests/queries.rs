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
