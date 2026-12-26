use crate::code::{NOTHING, TIP, asked, code, connect, pushed, row, told};
use crate::common::*;
use acloud::http::Method;
use acloud::serde_json::{Value, json};

fn with_key(w: &mut World, name: &str, server: &str) {
    let kept = w.app.run(|| acloud::secrets::set_for(name, "k3y", server));
    kept.unwrap();
}

fn asked_for(w: &mut World) -> Vec<(String, String)> {
    let sent = std::mem::take(&mut w.app.stand_ins().requests);
    let method = |method: &Method| format!("{method:?}").to_uppercase();
    sent.iter()
        .map(|one| (method(&one.method), one.url.clone()))
        .collect()
}

fn branch(w: &mut World, issue: i64, kind: &str, from: &str) -> Option<Value> {
    let body = json!({"kind": kind, "name": "WEB-1-rope", "from": from, "back": "/WEB/board"});
    let path = format!("/issues/{issue}/branch");
    asked(w, Method::Post, &path, &body)
}

fn repository(page: &str) -> Value {
    let mut report = pushed("main", TIP, TIP, &[]);
    report["repository"]["html_url"] = json!(page);
    report
}

#[test]
fn a_member_creates_a_branch_on_github_without_leaving_the_issue() {
    let mut w = World::new();
    let project = w.project("WEB");
    let rope = w.issue("WEB", "Rope");
    connect(&mut w, "WEB", "git").unwrap();
    let report = repository("https://github.com/harbour/web");
    told(&mut w, "git", project, &report);
    let place = |w: &mut World| w.read(&format!("/issue/{rope}"))["codePlaces"][0].clone();
    assert_eq!(place(&mut w)["creates"], false);
    assert!(branch(&mut w, rope, "git", "").is_none());
    with_key(&mut w, "github", "api.github.com");
    assert_eq!(place(&mut w)["creates"], true);
    let api = "https://api.github.com/repos/harbour/web";
    let mut answers = w.app.stand_ins();
    answers.answer(api, 200, r#"{"default_branch":"trunk"}"#);
    let start = format!("{api}/git/ref/heads/trunk");
    answers.answer(&start, 200, r#"{"object":{"sha":"abc123"}}"#);
    let refs = format!("{api}/git/refs");
    answers.answer(&refs, 201, "{}");
    drop(answers);
    assert!(branch(&mut w, rope, "git", "").is_some());
    let get = |url: &str| ("GET".to_owned(), url.to_owned());
    let post = ("POST".to_owned(), refs.clone());
    assert_eq!(asked_for(&mut w), [get(api), get(&start), post]);
    let made = row("branch", "WEB-1-rope", "open");
    assert_eq!(code(&mut w, rope), std::slice::from_ref(&made));
    let detail = w.read(&format!("/issue/{rope}"));
    let page = "https://github.com/harbour/web/tree/WEB-1-rope";
    assert_eq!(detail["code"][0]["url"], page);
    let mut heard = pushed("WEB-1-rope", NOTHING, TIP, &[]);
    heard["repository"]["html_url"] = json!("https://github.com/harbour/web");
    told(&mut w, "git", project, &heard);
    assert_eq!(code(&mut w, rope), [made]);
}

#[test]
fn a_server_of_ones_own_is_asked_only_when_an_administrator_entered_it() {
    let mut w = World::new();
    let project = w.project("WEB");
    let rope = w.issue("WEB", "Rope");
    connect(&mut w, "WEB", "git").unwrap();
    let report = repository("https://git.example/harbour/web");
    told(&mut w, "git", project, &report);
    w.app.stand_ins().server("code", "other.example", 443);
    with_key(&mut w, "gitea", "other.example");
    assert!(branch(&mut w, rope, "git", "").is_none());
    assert!(asked_for(&mut w).is_empty());
    w.app.stand_ins().server("code", "git.example", 443);
    with_key(&mut w, "gitea", "git.example");
    let address = "https://git.example/api/v1/repos/harbour/web/branches";
    w.app.stand_ins().answer(address, 409, "{}");
    assert!(branch(&mut w, rope, "git", "release/1").is_none());
    assert!(code(&mut w, rope).is_empty());
    w.app.stand_ins().answer(address, 201, "{}");
    w.member("WEB", BEN, "viewer");
    w.act(BEN);
    assert!(branch(&mut w, rope, "git", "").is_none());
    assert_eq!(asked_for(&mut w).len(), 1);
    w.act(ANNA);
    assert!(branch(&mut w, rope, "git", "").is_some());
    assert_eq!(code(&mut w, rope), [row("branch", "WEB-1-rope", "open")]);
}

#[test]
fn gitlab_is_asked_with_the_whole_path_and_the_branch_to_start_from() {
    let mut w = World::new();
    let project = w.project("WEB");
    let rope = w.issue("WEB", "Rope");
    connect(&mut w, "WEB", "gitlab").unwrap();
    let report = json!({"object_kind": "push", "ref": "refs/heads/main", "before": TIP, "after": TIP, "commits": [],
        "project": {"path_with_namespace": "harbour/ships/web", "web_url": "https://gitlab.com/harbour/ships/web"}});
    told(&mut w, "gitlab", project, &report);
    with_key(&mut w, "gitlab", "gitlab.com");
    let api = "https://gitlab.com/api/v4/projects/harbour%2Fships%2Fweb";
    w.app.stand_ins().answer(api, 201, "{}");
    assert!(branch(&mut w, rope, "gitlab", "release/1").is_some());
    let made = format!("{api}/repository/branches?branch=WEB-1-rope&ref=release%2F1");
    assert_eq!(asked_for(&mut w), [("POST".to_owned(), made)]);
}
