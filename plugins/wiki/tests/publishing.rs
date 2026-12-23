use std::time::Duration;

use crate::kit::{Wiki, is_refused, save, text};
use acloud::pages::Answer;
use acloud::prelude::Timestamp;
use acloud::serde_json::{Value, json};

fn planned(wiki: &mut Wiki, page: i64) -> String {
    let at = Timestamp::now().plus(Duration::from_secs(3600));
    wiki.put(&format!("/pages/{page}/plan"), json!({"at": at}));
    let held = wiki.app.stand_ins();
    let job = held.jobs.iter().find(|job| job.name == "publish_planned");
    job.map(|job| job.input.clone()).unwrap_or_default()
}

#[test]
fn a_draft_is_published_at_the_planned_time() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.page(space, None, "Plan", "one");
    save(wiki.ben(), page, "Plan", text("two"));
    let job = planned(&mut wiki, page);
    let edit = format!("/pages/{page}/edit");
    assert!(wiki.props(&edit)["draft"]["publish_at"].is_string());
    save(&mut wiki, page, "Better plan", text("three"));
    wiki.app.run_job("publish_planned", &job).unwrap();
    let seen = wiki.props(&format!("/pages/{page}"));
    assert_eq!(seen["page"]["title"], "Better plan");
    assert_eq!(seen["page"]["editor"]["id"], "2");
    assert_eq!(seen["page"]["version"], 2);
    wiki.app.run_job("publish_planned", &job).unwrap();
    assert_eq!(wiki.props(&format!("/pages/{page}"))["page"]["version"], 2);
}

#[test]
fn a_planned_draft_waits_when_the_page_or_the_right_changed() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(space, None, "Plan", "one");
    save(wiki.ben(), page, "Plan", text("two"));
    let stale = planned(&mut wiki, page);
    wiki.ada().publish(page, "Plan", text("newer"));
    wiki.app.run_job("publish_planned", &stale).unwrap();
    assert_eq!(wiki.props(&format!("/pages/{page}"))["page"]["version"], 2);
    let told = wiki.notified();
    assert!(told.contains(&("waiting".to_owned(), vec!["2".to_owned()])));
    let kept = wiki.ben().props(&format!("/pages/{page}/edit"));
    assert_eq!(kept["draft"]["publish_at"], Value::Null);

    let other = wiki.ada().page(space, None, "Other", "one");
    save(wiki.ben(), other, "Other", text("two"));
    let job = planned(&mut wiki, other);
    wiki.ada().grant("TEAM", "user", "2", "view");
    wiki.app.run_job("publish_planned", &job).unwrap();
    assert_eq!(wiki.props(&format!("/pages/{other}"))["page"]["version"], 1);
}

#[test]
fn a_plan_can_be_taken_back_and_lies_in_the_future() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "one");
    let path = format!("/pages/{page}/plan");
    let later = Timestamp::now().plus(Duration::from_secs(60));
    assert!(is_refused(&wiki.put(&path, json!({"at": later}))));
    save(&mut wiki, page, "Plan", text("two"));
    let past = Timestamp::now().minus(Duration::from_secs(60));
    assert!(is_refused(&wiki.put(&path, json!({"at": past}))));
    let job = planned(&mut wiki, page);
    wiki.delete(&path);
    assert!(
        wiki.app
            .stand_ins()
            .jobs
            .iter()
            .all(|job| job.name != "publish_planned")
    );
    wiki.app.run_job("publish_planned", &job).unwrap();
    assert_eq!(wiki.props(&format!("/pages/{page}"))["page"]["version"], 1);
}

#[test]
fn markdown_files_become_pages_for_those_who_may_write() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({"default_role": "view"}));
    let send = |wiki: &mut Wiki, name: &str, content: &[u8]| {
        wiki.app.stand_ins().attach(name, "text/markdown", content);
        wiki.post("/spaces/TEAM/import", json!({}))
    };
    let text = b"# Crane rules\n\nNever stand under a **load**.\n";
    assert_eq!(send(wiki.ben(), "crane.md", text), Answer::Denied);
    assert!(wiki.ada().found("q=crane").is_empty());
    send(&mut wiki, "crane.md", text);
    send(&mut wiki, "Tide notes.md", b"High at noon.");
    assert_eq!(wiki.found("q=load"), ["Crane rules"]);
    assert_eq!(wiki.found("q=noon"), ["Tide notes"]);
    assert!(is_refused(&send(&mut wiki, "x.md", b"\xff\xfe")));
    assert!(is_refused(&send(&mut wiki, "x.exe", b"MZ")));
}

#[test]
fn others_with_the_page_open_hear_of_every_change() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let mut told = |method: acloud::http::Method, path: &str, input: Value| {
        wiki.app.stand_ins().changes.clear();
        wiki.app.visit(method, path, &input);
        let found = wiki.app.stand_ins().changes.clone();
        let names = found.iter().map(|one| format!("{}:{}", one.kind, one.id));
        names.collect::<Vec<_>>().join(" ")
    };
    use acloud::http::Method::{Post, Put};
    let text = format!("text:{page}");
    let both = format!("text:{page} tree:{space}");
    let note = json!({"body": crate::kit::text("hello")});
    let look = json!({"emoji": "🚢", "cover": ""});
    let publish = json!({"title": "Plan", "doc": crate::kit::text("y"), "expected": 1});
    let at = |rest: &str| format!("/pages/{page}/{rest}");
    assert_eq!(told(Post, &at("comments"), note), text);
    assert_eq!(told(Put, &at("labels"), json!({"labels": ["a"]})), text);
    assert_eq!(told(Put, &at("look"), look), both);
    assert_eq!(told(Post, &at("publish"), publish), both);
    let locked = json!({"view": [{"kind": "user", "id": "2"}]});
    assert_eq!(told(Put, &at("restrictions"), locked), both);
    let gone = json!({"state": "trashed"});
    assert_eq!(told(Put, &at("state"), gone), both);
}

#[test]
fn a_tick_changes_the_page_but_makes_no_version_and_tells_nobody() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "comment");
    let item = |mark: &str, text: &str| {
        let mut one = crate::kit::paragraph(text);
        one["attrs"] = json!({"list": {"numId": null, "level": 0, "kind": "bullet", "format": "bullet", "text": mark}});
        one
    };
    let doc = json!({"type": "doc", "content": [item("☐", "Ropes"), {"type": "panel", "attrs": {"kind": "info"}, "content": [item("☐", "Lights")]}]});
    let page = wiki.draft(space, None, "Checks");
    wiki.publish(page, "Checks", doc);
    wiki.put(&format!("/pages/{page}/marks/watch"), json!({"on": true}));
    wiki.notified();
    let path = format!("/pages/{page}/tick");
    let tick = |item: usize, version: i32| json!({"version": version, "item": item, "done": true});
    assert_eq!(wiki.cleo().put(&path, tick(1, 1)), Answer::Denied);
    assert_eq!(wiki.ben().put(&path, tick(1, 1)), Answer::Done);
    assert_eq!(wiki.put(&path, tick(2, 1)), Answer::NotFound);
    assert_ne!(wiki.put(&path, tick(0, 9)), Answer::Done);
    assert!(wiki.notified().is_empty());
    let seen = wiki.ada().props(&format!("/pages/{page}"));
    assert_eq!(seen["page"]["version"], 1);
    let content = &seen["doc"]["content"];
    assert_eq!(content[0]["attrs"]["list"]["text"], "☐");
    assert_eq!(content[1]["content"][0]["attrs"]["list"]["text"], "☑");
}

#[test]
fn an_old_version_is_deleted_by_an_admin_and_the_rest_still_compares() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(space, None, "Plan", "one");
    wiki.publish(page, "Plan", text("two"));
    wiki.publish(page, "Plan", text("three"));
    let path = format!("/pages/{page}");
    let two = format!("{path}/versions/2");
    assert_eq!(wiki.ben().delete(&two), Answer::Denied);
    assert!(is_refused(
        &wiki.ada().delete(&format!("{path}/versions/3"))
    ));
    let back = Answer::Redirect(format!("{path}/history"));
    assert_eq!(wiki.delete(&two), back);
    assert_eq!(wiki.delete(&two), Answer::NotFound);
    let seen = wiki.props(&format!("{path}/history?from=2&to=3"));
    let compared = (&seen["compared"]["from"], &seen["compared"]["to"]);
    assert_eq!(compared, (&json!(1), &json!(3)));
    assert_eq!(seen["versions"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        wiki.get(&format!("{path}/history?show=2")),
        Answer::NotFound
    );
    wiki.publish(page, "Plan", text("four"));
    assert_eq!(wiki.props(&path)["page"]["version"], 4);
}
