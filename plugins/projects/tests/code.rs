use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

pub const NOTHING: &str = "0000000000000000000000000000000000000000";
pub const TIP: &str = "4f1c0b7e2d9a4c6f8b3e5d7a9c1b2e4f6a8d0c2e";

pub fn asked(w: &mut World, method: Method, address: &str, body: &Value) -> Option<Value> {
    match w.app.visit(method, address, body) {
        Answer::Data(found) => acloud::serde_json::from_str(&found).ok(),
        Answer::Redirect(_) => Some(Value::Null),
        _ => None,
    }
}

pub fn connect(w: &mut World, key: &str, kind: &str) -> Option<Value> {
    let path = format!("/{key}/sources");
    asked(w, Method::Post, &path, &json!({"kind": kind}))
}

pub fn told(w: &mut World, kind: &str, project: i64, report: &Value) {
    let body = report.to_string();
    w.app.report(kind, project, body.as_bytes()).unwrap();
}

pub fn code(w: &mut World, issue: i64) -> Vec<(String, String, String)> {
    let word = |item: &Value, name: &str| item[name].as_str().unwrap_or_default().to_owned();
    let detail = w.read(&format!("/issue/{issue}"));
    let items = detail["code"].as_array().unwrap();
    let mut found: Vec<_> = items
        .iter()
        .map(|item| (word(item, "kind"), word(item, "title"), word(item, "state")))
        .collect();
    found.sort();
    found
}

pub fn row(kind: &str, title: &str, state: &str) -> (String, String, String) {
    (kind.to_owned(), title.to_owned(), state.to_owned())
}

pub fn pushed(branch: &str, before: &str, after: &str, messages: &[&str]) -> Value {
    let commits: Vec<Value> = messages
        .iter()
        .enumerate()
        .map(|(at, message)| {
            json!({"id": format!("{at}{}", &TIP[1..]), "message": message,
                "url": format!("https://git.example/harbour/web/commit/{at}"),
                "timestamp": "2026-12-20T10:00:00+01:00",
                "author": {"name": "Nele Kai", "email": "nele@example.org"}})
        })
        .collect();
    json!({"ref": format!("refs/heads/{branch}"), "before": before, "after": after,
        "compare_url": "https://git.example/compare", "commits": commits,
        "repository": {"full_name": "harbour/web", "html_url": "https://git.example/harbour/web"},
        "pusher": {"login": "nele"}})
}

fn pull(title: &str, state: &str, merged: bool, at: &str) -> Value {
    json!({"action": "edited", "number": 7, "repository": {"full_name": "harbour/web"},
        "pull_request": {"number": 7, "title": title, "state": state, "merged": merged,
            "html_url": "https://git.example/harbour/web/pulls/7", "updated_at": at,
            "user": {"login": "nele"}, "head": {"ref": "web-1-rope"}}})
}

fn built(conclusion: &Value, at: &str) -> Value {
    json!({"action": "completed", "repository": {"full_name": "harbour/web"},
        "workflow_run": {"name": "Tests", "head_branch": "web-1-rope", "conclusion": conclusion,
            "html_url": "javascript:alert(1)", "updated_at": at,
            "head_commit": {"message": "Tidy"}}})
}

#[test]
fn a_push_shows_branches_and_commits_on_the_issues_they_name() {
    let mut w = World::new();
    let project = w.project("WEB");
    let (rope, bell) = (w.issue("WEB", "Rope"), w.issue("WEB", "Bell"));
    let opened = connect(&mut w, "WEB", "git").unwrap();
    assert!(!opened["url"].as_str().unwrap().is_empty());
    assert!(!opened["secret"].as_str().unwrap().is_empty());
    let messages = ["WEB-1 Splice the rope\n\nAlso WEB-2", "Nothing named"];
    let push = pushed("web-1-rope", NOTHING, TIP, &messages);
    told(&mut w, "git", project, &push);
    told(&mut w, "git", project, &push);
    let commit = row("commit", "WEB-1 Splice the rope", "");
    let branch = row("branch", "web-1-rope", "open");
    assert_eq!(code(&mut w, rope), [branch, commit.clone()]);
    assert_eq!(code(&mut w, bell), std::slice::from_ref(&commit));
    let detail = w.read(&format!("/issue/{rope}"));
    let held = detail["code"].as_array().unwrap();
    let branch = held.iter().find(|item| item["kind"] == "branch").unwrap();
    assert_eq!(
        branch["url"],
        "https://git.example/harbour/web/src/branch/web-1-rope"
    );
    assert_eq!(
        detail["codePlaces"],
        json!([{"kind": "git", "page": "https://git.example/harbour/web", "creates": false}])
    );
    let gone = pushed("web-1-rope", TIP, NOTHING, &[]);
    told(&mut w, "git", project, &gone);
    assert_eq!(code(&mut w, rope), [commit]);
}

#[test]
fn a_pull_request_and_its_build_follow_what_is_reported_last() {
    let mut w = World::new();
    let project = w.project("WEB");
    let rope = w.issue("WEB", "Rope");
    connect(&mut w, "WEB", "git").unwrap();
    let later = pull("Rope", "closed", true, "2026-12-21T12:00:00Z");
    told(&mut w, "git", project, &later);
    let early = pull("Rope", "open", false, "2026-12-21T09:00:00Z");
    told(&mut w, "git", project, &early);
    told(
        &mut w,
        "git",
        project,
        &built(&Value::Null, "2026-12-21T09:00:00Z"),
    );
    told(
        &mut w,
        "git",
        project,
        &built(&json!("failure"), "2026-12-21T09:05:00Z"),
    );
    let build = row("build", "Tests · web-1-rope", "failed");
    assert_eq!(code(&mut w, rope), [build, row("pull", "Rope", "merged")]);
    let detail = w.read(&format!("/issue/{rope}"));
    let held = detail["code"].as_array().unwrap();
    let build = held.iter().find(|item| item["kind"] == "build").unwrap();
    assert_eq!(build["url"], "", "only web addresses are kept");
    for (query, expected) in [
        ("pullRequest = merged", vec!["WEB-1"]),
        ("pullRequest in (open, draft)", vec![]),
        ("build = failed AND pullRequest != open", vec!["WEB-1"]),
        ("commit is empty AND build is not empty", vec!["WEB-1"]),
        ("branch is not empty", vec![]),
    ] {
        assert_eq!(w.found(query), expected, "{query}");
    }
}

#[test]
fn gitlab_speaks_its_own_way() {
    let mut w = World::new();
    let project = w.project("WEB");
    let rope = w.issue("WEB", "Rope");
    connect(&mut w, "WEB", "gitlab").unwrap();
    let place =
        json!({"path_with_namespace": "harbour/web", "web_url": "https://lab.example/harbour/web"});
    let mut push = pushed("WEB-1-rope", NOTHING, TIP, &["WEB-1 Splice"]);
    push["object_kind"] = json!("push");
    push["project"] = place.clone();
    told(&mut w, "gitlab", project, &push);
    let request = json!({"object_kind": "merge_request", "project": place, "user": {"name": "Nele"},
        "object_attributes": {"iid": 3, "title": "Draft: rope", "state": "opened", "draft": true,
            "source_branch": "WEB-1-rope", "url": "https://lab.example/3", "updated_at": "2026-12-21 09:00:00 UTC"}});
    told(&mut w, "gitlab", project, &request);
    let pipeline = json!({"object_kind": "pipeline", "project": place, "user": {"name": "Nele"},
        "object_attributes": {"id": 91, "ref": "WEB-1-rope", "status": "success",
            "created_at": "2026-12-21 09:00:00 UTC"}, "commit": {"message": "Tidy"}});
    told(&mut w, "gitlab", project, &pipeline);
    assert_eq!(
        code(&mut w, rope),
        [
            row("branch", "WEB-1-rope", "open"),
            row("build", "Pipeline 91 · WEB-1-rope", "passed"),
            row("commit", "WEB-1 Splice", ""),
            row("pull", "Draft: rope", "draft"),
        ]
    );
}

#[test]
fn a_merged_pull_request_moves_the_issue_by_a_rule_once() {
    let mut w = World::new();
    let project = w.project("WEB");
    let rope = w.issue("WEB", "Rope");
    let done = w.named("WEB", "statuses", "Done");
    let steps = json!([{"actions": [{"kind": "move", "argument": done.to_string()},
        {"kind": "comment", "argument": "Merged"}]}]);
    w.send(
        "/WEB/rules",
        json!({"name": "Merged", "event": "pullMerged", "steps": steps}),
    );
    connect(&mut w, "WEB", "git").unwrap();
    let merged = |at: &str| pull("Rope", "closed", true, at);
    told(&mut w, "git", project, &merged("2026-12-21T12:00:00Z"));
    told(&mut w, "git", project, &merged("2026-12-21T12:01:00Z"));
    w.app.run_jobs().unwrap();
    let detail = w.read(&format!("/issue/{rope}"));
    assert_eq!(detail["issue"]["statusId"], done);
    assert_eq!(detail["comments"].as_array().unwrap().len(), 1);
}

#[test]
fn a_report_reaches_only_its_own_project_and_only_admins_connect() {
    let mut w = World::new();
    let (web, _) = (w.project("WEB"), w.project("OPS"));
    let other = w.issue("OPS", "Crane");
    connect(&mut w, "WEB", "git").unwrap();
    let push = pushed("main", TIP, TIP, &["OPS-1 Sneaked in", "WEB-9 Unknown"]);
    told(&mut w, "git", web, &push);
    assert!(code(&mut w, other).is_empty());
    told(&mut w, "git", web, &json!({"zen": "Keep it simple"}));
    told(&mut w, "git", 999, &push);
    assert!(connect(&mut w, "WEB", "svn").is_none());
    w.member("WEB", BEN, "member");
    w.act(BEN);
    assert!(connect(&mut w, "WEB", "git").is_none());
    let close = |w: &mut World| asked(w, Method::Delete, "/WEB/sources/git", &json!({"back": "/"}));
    assert!(close(&mut w).is_none());
    w.act(ANNA);
    assert!(close(&mut w).is_some());
    assert!(close(&mut w).is_none());
}

#[test]
fn an_archived_project_listens_no_more_and_a_moved_issue_is_still_found() {
    let mut w = World::new();
    let project = w.project("WEB");
    w.project("OPS");
    let rope = w.issue("WEB", "Rope");
    let left = w.issue("WEB", "Left");
    connect(&mut w, "WEB", "git").unwrap();
    let path = format!("/issues/{rope}/project");
    assert!(asked(&mut w, Method::Post, &path, &json!({"project": "OPS"})).is_some());
    let push = pushed("main", TIP, TIP, &["WEB-1 Splice"]);
    told(&mut w, "git", project, &push);
    assert_eq!(code(&mut w, rope).len(), 1);
    w.put("/WEB", json!({"archived": true}));
    let push = pushed("main", TIP, TIP, &["WEB-2 Late"]);
    told(&mut w, "git", project, &push);
    w.put("/WEB", json!({"archived": false}));
    assert!(code(&mut w, left).is_empty());
}

#[test]
fn a_deployment_reaches_the_issues_of_its_commit() {
    let mut w = World::new();
    let project = w.project("WEB");
    let rope = w.issue("WEB", "Rope");
    connect(&mut w, "WEB", "git").unwrap();
    connect(&mut w, "WEB", "gitlab").unwrap();
    let push = pushed("main", TIP, TIP, &["WEB-1 Splice"]);
    told(&mut w, "git", project, &push);
    let sha = push["commits"][0]["id"].clone();
    let report = json!({"repository": {"full_name": "harbour/web"},
        "deployment": {"environment": "Production", "ref": "main", "sha": sha, "description": null},
        "deployment_status": {"state": "success", "environment_url": "https://harbour.example/",
            "updated_at": "2026-12-22T09:00:00Z", "creator": {"login": "nele"}}});
    told(&mut w, "git", project, &report);
    let lab = json!({"object_kind": "deployment", "status": "failed", "environment": "Staging",
        "project": {"path_with_namespace": "harbour/web"}, "ref": "main", "commit_title": "Tidy",
        "commit_url": format!("https://lab.example/-/commit/{}", sha.as_str().unwrap())});
    told(&mut w, "gitlab", project, &lab);
    assert_eq!(
        code(&mut w, rope),
        [
            row("commit", "WEB-1 Splice", ""),
            row("deploy", "Production", "passed"),
            row("deploy", "Staging", "failed"),
        ]
    );
}

fn sha(at: usize) -> String {
    format!("{at:040}").replace('0', "a")
}

fn commits(branch: &str, before: &str, numbers: &[(usize, &str)]) -> Value {
    let sent = numbers.iter().map(|(at, message)| {
        json!({"id": sha(*at), "message": message, "timestamp": "2026-12-20T10:00:00Z"})
    });
    let sent: Vec<Value> = sent.collect();
    json!({"ref": format!("refs/heads/{branch}"), "before": before,
        "after": sent.last().unwrap()["id"], "commits": sent,
        "repository": {"full_name": "harbour/web"}, "pusher": {"login": "nele"}})
}

fn delivery(at: usize, state: &str, minute: usize) -> Value {
    json!({"repository": {"full_name": "harbour/web"},
        "deployment": {"environment": "Production", "ref": "main", "sha": sha(at)},
        "deployment_status": {"state": state, "updated_at": format!("2026-12-22T09:{minute:02}:00Z")}})
}

fn deliveries(w: &mut World, issues: &[i64]) -> Vec<String> {
    let mut found = Vec::new();
    for issue in issues {
        let held = code(w, *issue).into_iter().find(|item| item.0 == "deploy");
        found.push(held.map(|item| item.2).unwrap_or_default());
    }
    found
}

#[test]
fn a_deployment_reaches_everything_since_the_last_one() {
    let mut w = World::new();
    let project = w.project("WEB");
    let all: Vec<i64> = ["Rope", "Bell", "Mast", "Keel"]
        .iter()
        .map(|name| w.issue("WEB", name))
        .collect();
    connect(&mut w, "WEB", "git").unwrap();
    let first = commits("main", NOTHING, &[(1, "WEB-1 Splice"), (2, "Tidy")]);
    let side = commits("bell", NOTHING, &[(3, "WEB-2 Cast"), (4, "Polish")]);
    told(&mut w, "git", project, &first);
    told(&mut w, "git", project, &side);
    told(&mut w, "git", project, &delivery(2, "success", 1));
    assert_eq!(deliveries(&mut w, &all), ["passed", "", "", ""]);
    let merged = [(3, "WEB-2 Cast"), (4, "Polish"), (5, "Merge bell")];
    told(&mut w, "git", project, &commits("main", &sha(2), &merged));
    let later = commits("main", &sha(5), &[(6, "WEB-3 Raise"), (7, "Tidy")]);
    told(&mut w, "git", project, &later);
    let after = commits("main", &sha(7), &[(8, "WEB-4 Lay")]);
    told(&mut w, "git", project, &after);
    told(&mut w, "git", project, &delivery(7, "in_progress", 2));
    assert_eq!(
        deliveries(&mut w, &all),
        ["passed", "running", "running", ""]
    );
    told(&mut w, "git", project, &delivery(7, "success", 3));
    told(&mut w, "git", project, &delivery(2, "inactive", 4));
    assert_eq!(deliveries(&mut w, &all), ["passed", "passed", "passed", ""]);
    told(&mut w, "git", project, &delivery(8, "failure", 5));
    assert_eq!(
        deliveries(&mut w, &all),
        ["passed", "passed", "passed", "failed"]
    );
    told(&mut w, "git", project, &delivery(7, "inactive", 6));
    assert_eq!(
        deliveries(&mut w, &all),
        ["stopped", "stopped", "stopped", "failed"]
    );
}
