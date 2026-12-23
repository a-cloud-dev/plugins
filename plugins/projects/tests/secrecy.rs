#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use acloud::http::Method;
use acloud::serde_json::{Value, json};
use common::*;

const WORD: &str = "Zebracrossing";

fn level(w: &mut World, name: &str, rest: Value) -> i64 {
    let mut level = json!({"name": name});
    level
        .as_object_mut()
        .unwrap()
        .extend(rest.as_object().unwrap().clone());
    let change = json!({"action": "setSecurity", "level": level});
    w.send("/SEC/config", change);
    w.named("SEC", "security", name)
}

fn harbour() -> (World, i64, i64) {
    let mut w = World::new();
    w.send("/", json!({"key": "SEC", "name": "SEC", "kind": "scrum"}));
    w.member("SEC", BEN, "member");
    w.member("SEC", MIA, "member");
    let closed = level(&mut w, "Board only", json!({"people": ["anna", "mia"]}));
    let id = w.issue("SEC", WORD);
    w.app
        .patch(&format!("/issue/{id}"), &json!({"securityId": closed}));
    (w, id, closed)
}

fn addresses(open: &str) -> (Vec<String>, Vec<String>) {
    let query = encoded(&format!("text ~ {WORD}"));
    let linked = encoded("issue in linkedIssues(SEC-1) OR parent = SEC-1 OR key = SEC-1");
    let mut api: Vec<String> = ["", "/board", "/backlog", "/roadmap", "/releases", "/config"]
        .map(|part| format!("/SEC{part}"))
        .to_vec();
    api.extend([
        format!("/search?q={query}"),
        format!("/search?q={linked}"),
        format!("/export?q={query}"),
        "/export?q=project%20%3D%20SEC".to_owned(),
        format!("/quick?q={WORD}"),
        "/quick?q=SEC-1".to_owned(),
        "/".to_owned(),
        "/directory".to_owned(),
        "/dashboard".to_owned(),
        format!("/SEC/issues/{open}"),
        "/SEC/people".to_owned(),
    ]);
    let mut pages: Vec<String> = [
        "board",
        "backlog",
        "roadmap",
        "issues",
        "releases",
        "settings",
        "summary",
        "calendar",
        "calendar?view=week",
    ]
    .map(|part| format!("/SEC/{part}"))
    .to_vec();
    pages.extend(["/", "/projects", "/dashboard", "/search?q="].map(str::to_owned));
    let kinds = [
        "burndown",
        "burnup",
        "sprint",
        "flow",
        "cycle",
        "stays",
        "loads",
        "tracked",
        "epic",
        "version",
        "throughput",
    ];
    for kind in kinds {
        api.push(format!("/SEC/reports?kind={kind}&days=30"));
        pages.push(format!("/SEC/reports?kind={kind}"));
    }
    (api, pages)
}

fn traces(w: &mut World, open: &str) -> Vec<String> {
    let (api, pages) = addresses(open);
    let mut found = Vec::new();
    for address in api {
        let body = String::from_utf8_lossy(&w.get(&address).body).into_owned();
        if body.contains(WORD) || body.contains("SEC-1\"") {
            found.push(address);
        }
    }
    for address in pages {
        let answer = format!("{:?}", w.app.visit(Method::Get, &address, &json!({})));
        if answer.contains(WORD) || answer.contains("SEC-1\\") {
            found.push(format!("page {address}"));
        }
    }
    found
}

#[test]
fn an_issue_with_a_level_leaves_no_trace_for_the_others() {
    let (mut w, id, _) = harbour();
    let sprint = w.send("/SEC/sprints", json!({"name": "First"}))["id"].clone();
    let other = w.issue("SEC", "Open to all");
    w.send(
        &format!("/issue/{other}/links"),
        json!({"issue": "SEC-1", "kind": "blocks"}),
    );
    for issue in [id, other] {
        let to = json!({"ids": [issue], "sprintId": sprint, "patch": {"points": 3}});
        w.send("/issue/bulk", to);
        w.send(&format!("/issue/{issue}/worklogs"), json!({"minutes": 30}));
    }
    let span = json!({"startsAt": 1_700_000_000, "endsAt": 1_900_000_000});
    w.send(&format!("/sprint/{sprint}/start"), span);
    w.act(MIA);
    assert_eq!(w.found(&format!("text ~ {WORD}")), ["SEC-1"]);
    assert!(traces(&mut w, "SEC-2").len() > 10);

    w.act(BEN);
    assert_eq!(traces(&mut w, "SEC-2"), Vec::<String>::new());
    assert_eq!(w.found("project = SEC"), ["SEC-2"]);
    let detail = w.read("/SEC/issues/SEC-2");
    assert_eq!(detail["links"], json!([]));
}

#[test]
fn nobody_outside_the_level_reads_or_changes_the_issue() {
    let (mut w, id, _) = harbour();
    w.act(BEN);
    assert_eq!(w.get("/SEC/issues/SEC-1").status, 404);
    assert_eq!(w.get(&format!("/issue/{id}")).status, 404);
    assert_eq!(w.get(&format!("/issue/{id}/picks")).status, 404);
    let patch = json!({"summary": "Mine now"});
    assert_eq!(w.app.patch(&format!("/issue/{id}"), &patch).status, 404);
    let body = json!({"body": doc("hello"), "minutes": 5, "issue": "SEC-2", "kind": "blocks"});
    for part in ["comments", "worklogs", "links"] {
        let path = format!("/issue/{id}/{part}");
        assert_eq!(w.app.post(&path, &body).status, 404, "{part}");
    }
    assert_eq!(w.app.delete(&format!("/issue/{id}")).status, 404);
    let bulk = json!({"ids": [id], "patch": {"summary": "Mine now"}});
    assert_eq!(w.send("/issue/bulk", bulk)["failed"], 1);
    w.act(MIA);
    assert_eq!(w.read("/SEC/issues/SEC-1")["issue"]["summary"], WORD);
}

#[test]
fn messages_and_the_shared_search_keep_the_secret() {
    let (mut w, id, _) = harbour();
    let before = w.app.stand_ins().notifications.len();
    let body = json!({"body": doc("ask @Ben and @Mia")});
    w.send(&format!("/issue/{id}/comments"), body);
    let to: Vec<String> = w.app.stand_ins().notifications[before..]
        .iter()
        .flat_map(|(to, _)| to.clone())
        .collect();
    assert_eq!(to, ["mia"]);
    let watch = json!({"watching": true, "person": "ben"});
    assert_eq!(w.app.put(&format!("/issue/{id}/watch"), &watch).status, 422);
    let entries = w.app.search_entries(None, 100).unwrap().entries;
    assert!(entries.iter().all(|entry| !entry.title.contains(WORD)));

    let open = json!({"securityId": null});
    let opened = w.app.patch(&format!("/issue/{id}"), &open);
    w.ok(opened);
    let entries = w.app.search_entries(None, 100).unwrap().entries;
    assert!(entries.iter().any(|entry| entry.title.contains(WORD)));
    w.act(BEN);
    assert_eq!(w.found("project = SEC"), ["SEC-1"]);
}

#[test]
fn reporter_and_assignee_see_it_and_nobody_locks_themselves_out() {
    let (mut w, id, closed) = harbour();
    let path = format!("/issue/{id}");
    let given = w.app.patch(&path, &json!({"assigneeId": "ben"}));
    w.ok(given);
    w.act(BEN);
    assert_eq!(w.found("level = \"board only\""), ["SEC-1"]);
    assert_eq!(w.found("level is empty"), Vec::<String>::new());
    let away = json!({"assigneeId": null});
    assert_eq!(w.app.patch(&path, &away).status, 422);
    let own = w.issue("SEC", "Ben reports");
    let secret = json!({"securityId": closed});
    let marked = w.app.patch(&format!("/issue/{own}"), &secret);
    w.ok(marked);
    assert_eq!(w.found("level = \"Board only\"").len(), 2);
    w.act(ANNA);
    let taken = w.app.patch(&path, &away);
    w.ok(taken);
    w.act(BEN);
    assert_eq!(w.get("/SEC/issues/SEC-1").status, 404);
}

#[test]
fn a_level_is_given_by_role_by_default_and_to_subtasks() {
    let (mut w, id, _) = harbour();
    let admins = level(&mut w, "Admins", json!({"least": 3, "standard": true}));
    let made = w.issue("SEC", "Born secret");
    assert_eq!(
        w.read("/SEC/issues/SEC-2")["issue"]["securityId"],
        json!(admins)
    );
    let task = w.named("SEC", "types", "Subtask");
    let child = json!({"typeId": task, "summary": "Below", "parentId": made});
    let child = w.send("/SEC/issues", child)["id"].clone();
    let path = format!("/issue/{child}");
    let own = json!({"securityId": null});
    assert_eq!(w.app.patch(&path, &own).status, 422);
    w.act(MIA);
    assert_eq!(w.found("project = SEC"), ["SEC-1"]);
    w.act(ANNA);
    let opened = w.app.patch(&format!("/issue/{made}"), &own);
    w.ok(opened);
    w.act(MIA);
    assert_eq!(w.found("project = SEC ORDER BY key").len(), 3);

    w.act(BEN);
    let change = json!({"action": "setSecurity", "level": {"name": "Mine", "people": ["ben"]}});
    assert_eq!(w.app.post("/SEC/config", &change).status, 403);
    let seen = w.config("SEC")["security"].clone();
    assert!(!seen.to_string().contains("mia"));
    w.act(ANNA);
    let used = w.named("SEC", "security", "Board only");
    let drop = json!({"action": "deleteSecurity", "id": used});
    assert_eq!(w.app.post("/SEC/config", &drop).status, 422);
    assert_eq!(w.app.delete(&format!("/issue/{id}")).status, 204);
    w.send("/SEC/config", drop);
    let nobody = json!({"action": "setSecurity", "level": {"name": "Nobody"}});
    assert_eq!(w.app.post("/SEC/config", &nobody).status, 422);
}

#[test]
fn a_person_without_the_project_is_no_help_from_a_level() {
    let (mut w, _, _) = harbour();
    let members = w.read("/SEC/members");
    let mia = members
        .as_array()
        .unwrap()
        .iter()
        .find(|member| member["userId"] == "mia")
        .unwrap()["id"]
        .clone();
    w.app.delete(&format!("/SEC/members/{mia}"));
    w.act(MIA);
    assert_eq!(w.found(&format!("text ~ {WORD}")), Vec::<String>::new());
    assert_eq!(w.get("/SEC/issues/SEC-1").status, 404);
}
