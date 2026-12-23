mod kit;

use std::time::Duration;

use acloud::pages::Answer;
use acloud::prelude::Timestamp;
use acloud::serde_json::{Value, json};
use kit::{Wiki, is_refused, save, text};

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
