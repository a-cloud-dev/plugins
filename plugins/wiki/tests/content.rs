mod kit;

use std::thread;
use std::time::Duration;

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::prelude::Timestamp;
use acloud::serde_json::{Value, json};
use kit::{Wiki, is_refused, linked, mention, text, titles};

fn save(wiki: &mut Wiki, page: i64, title: &str, doc: Value) -> Answer {
    wiki.put(
        &format!("/pages/{page}/draft"),
        json!({"title": title, "doc": doc}),
    )
}

#[test]
fn a_new_page_is_private_until_published_and_each_publish_makes_a_version() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.draft(space, None, "Plan");
    let path = format!("/pages/{page}");
    assert_eq!(wiki.ben().get(&path), Answer::NotFound);
    assert_eq!(
        titles(&wiki.props("/spaces/TEAM/pages")["frame"]["tree"]),
        ["Home"]
    );
    wiki.ada();
    assert!(matches!(
        save(&mut wiki, page, "Plan B", text("first")),
        Answer::Data(_)
    ));
    assert_eq!(
        wiki.props(&format!("{path}/edit"))["draft"]["title"],
        "Plan B"
    );
    wiki.publish(page, "Plan B", text("first"));
    wiki.publish(page, "Plan B", text("second"));
    let history = wiki.ben().props(&format!("{path}/history?from=1&to=2"));
    assert_eq!(history["versions"][0]["number"], 2);
    let kinds: Vec<&str> = history["compared"]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["kind"].as_str())
        .collect();
    assert_eq!(kinds, ["removed", "added"]);
    let untouched = wiki.props(&format!("{path}/history?from=2&to=2"));
    assert_eq!(untouched["compared"]["lines"], json!([]));
}

#[test]
fn drafts_are_private_and_publishing_over_a_newer_version_asks_first() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.page(space, None, "Plan", "one");
    let path = format!("/pages/{page}");
    save(wiki.ben(), page, "Plan", text("by ben"));
    let edit = wiki.ada().props(&format!("{path}/edit"));
    assert_eq!(edit["draft"]["doc"], text("one"));
    assert_eq!(edit["others"][0]["person"], "Ben Cole");
    wiki.publish(page, "Plan", text("by ada"));
    let edit = wiki.ben().props(&format!("{path}/edit"));
    assert_eq!(
        (&edit["draft"]["base"], &edit["draft"]["version"]),
        (&json!(1), &json!(2))
    );
    let mut input = json!({"title": "Plan", "doc": text("by ben"), "expected": 1});
    let answer = wiki.post(&format!("{path}/publish"), input.clone());
    assert!(matches!(&answer, Answer::Invalid(fields) if fields[0].0 == "version"));
    input["expected"] = json!(2);
    assert_eq!(
        wiki.post(&format!("{path}/publish"), input),
        Answer::Redirect(path.clone())
    );
    assert_eq!(wiki.props(&path)["doc"], text("by ben"));
}

#[test]
fn two_people_publishing_at_once_do_not_overwrite_each_other() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.page(space, None, "Plan", "one");
    let first = wiki.app.session();
    let second = wiki.app.session();
    let publish = |person: &'static str, session: acloud::testing::Session| {
        thread::spawn(move || {
            let mut app = session.open().expect("a second connection");
            app.sign_in(person, "Someone");
            let input = json!({"title": "Plan", "doc": text(person), "expected": 1});
            app.visit(Method::Post, &format!("/pages/{page}/publish"), &input)
        })
    };
    let answers =
        [publish("1", first), publish("2", second)].map(|one| one.join().expect("it answers"));
    let won = answers
        .iter()
        .filter(|one| matches!(one, Answer::Redirect(_)));
    assert_eq!(won.count(), 1);
    assert_eq!(wiki.props(&format!("/pages/{page}"))["page"]["version"], 2);
}

#[test]
fn refused_texts_and_discarded_drafts_change_nothing() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.draft(space, None, "Plan");
    assert!(is_refused(&save(
        &mut wiki,
        page,
        "Plan",
        json!({"type": "x"})
    )));
    assert!(is_refused(&save(
        &mut wiki,
        page,
        &"x".repeat(251),
        text("a")
    )));
    let nameless = json!({"title": " ", "doc": text("a")});
    assert!(is_refused(
        &wiki.post(&format!("/pages/{page}/publish"), nameless)
    ));
    let gone = wiki.delete(&format!("/pages/{page}/draft"));
    assert_eq!(gone, Answer::Redirect("/".to_owned()));
    assert_eq!(wiki.get(&format!("/pages/{page}")), Answer::NotFound);
    let kept = wiki.page(space, None, "Kept", "one");
    save(&mut wiki, kept, "Kept", text("two"));
    let back = wiki.delete(&format!("/pages/{kept}/draft"));
    assert_eq!(back, Answer::Redirect(format!("/pages/{kept}")));
    assert_eq!(
        wiki.props(&format!("/pages/{kept}/edit"))["draft"]["doc"],
        text("one")
    );
}

#[test]
fn restoring_a_version_publishes_it_again() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "one");
    wiki.publish(page, "Plan 2", text("two"));
    wiki.post(&format!("/pages/{page}/versions/1/restore"), json!({}));
    let seen = wiki.props(&format!("/pages/{page}"));
    assert_eq!(
        (&seen["page"]["title"], &seen["page"]["version"]),
        (&json!("Plan"), &json!(3))
    );
    let history = wiki.props(&format!("/pages/{page}/history?show=2"));
    assert_eq!(history["versions"][0]["restored"], 1);
    assert_eq!(history["shown"]["title"], "Plan 2");
}

#[test]
fn a_viewer_reads_but_never_writes() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "one");
    wiki.grant("TEAM", "user", "2", "view");
    let path = format!("/pages/{page}");
    let ben = wiki.ben();
    assert!(matches!(ben.get(&path), Answer::Page(_)));
    assert!(matches!(
        ben.get(&format!("{path}/history")),
        Answer::Page(_)
    ));
    assert_eq!(ben.get(&format!("{path}/edit")), Answer::Denied);
    assert_eq!(save(ben, page, "x", text("x")), Answer::Denied);
    let publish = json!({"title": "x", "doc": text("x")});
    assert_eq!(
        ben.post(&format!("{path}/publish"), publish),
        Answer::Denied
    );
    let comment = json!({"body": text("x")});
    assert_eq!(
        ben.post(&format!("{path}/comments"), comment),
        Answer::Denied
    );
    assert_eq!(
        ben.put(&format!("{path}/labels"), json!({"labels": []})),
        Answer::Denied
    );
    assert_eq!(
        ben.put(&format!("{path}/state"), json!({"state": "trashed"})),
        Answer::Denied
    );
    assert_eq!(
        ben.post(&format!("{path}/versions/1/restore"), json!({})),
        Answer::Denied
    );
    assert_eq!(ben.get(&format!("{path}/restrictions")), Answer::Denied);
    assert_eq!(ben.get("/spaces/TEAM/trash"), Answer::Denied);
}

#[test]
fn a_stranger_sees_nothing_of_a_space() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "harbour");
    let open = wiki.space("open", json!({"default_role": "view"}));
    let known = wiki.page(open, None, "Known", "x");
    wiki.publish(page, "Plan", linked(known));
    assert_eq!(
        titles(&wiki.props(&format!("/pages/{known}"))["backlinks"]),
        ["Plan"]
    );
    let ben = wiki.ben();
    for path in ["", "/edit", "/history", "/export", "/restrictions"] {
        assert_eq!(ben.get(&format!("/pages/{page}{path}")), Answer::NotFound);
    }
    for path in ["", "/pages", "/settings", "/trash", "/export", "/templates"] {
        assert_eq!(ben.get(&format!("/spaces/TEAM{path}")), Answer::NotFound);
    }
    assert!(ben.found("q=see").is_empty());
    assert!(ben.found("space=TEAM").is_empty());
    assert_eq!(ben.data("/find/pages?q=plan"), json!([]));
    assert_eq!(
        ben.props(&format!("/pages/{known}"))["backlinks"],
        json!([])
    );
    let home = ben.props("/");
    assert_eq!(titles(&home["updated"]), ["Known", "Home"]);
}

#[test]
fn mentions_watchers_and_space_watchers_hear_of_a_change_once() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    wiki.grant("TEAM", "user", "3", "view");
    let page = wiki.page(space, None, "Plan", "x");
    let on = json!({"on": true});
    wiki.ben()
        .put(&format!("/pages/{page}/marks/watch"), on.clone());
    wiki.ben().put("/spaces/TEAM/marks/watch", on.clone());
    wiki.ada().put(&format!("/pages/{page}/marks/watch"), on);
    wiki.notified();
    wiki.publish(page, "Plan", mention(3));
    let heard = wiki.notified();
    assert_eq!(
        heard,
        [
            ("mention".to_owned(), vec!["3".to_owned()]),
            ("changed".to_owned(), vec!["2".to_owned()])
        ]
    );
    wiki.publish(page, "Plan", mention(3));
    assert_eq!(wiki.notified().len(), 1);
    let quiet = json!({"title": "Plan", "doc": text("typo"), "quiet": true});
    wiki.post(&format!("/pages/{page}/publish"), quiet);
    assert!(wiki.notified().is_empty());
    wiki.page(space, None, "New", "x");
    assert_eq!(
        wiki.notified(),
        [("added".to_owned(), vec!["2".to_owned()])]
    );
}

#[test]
fn pictures_in_a_text_become_attachments_and_only_true_pictures_are_shown() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let png = b"\x89PNG\r\n\x1a\n1234567890";
    let real = wiki.app.stand_ins().attach("map.png", "image/png", png);
    let doc = json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "image", "attrs": {"src": format!("upload:{}", real.id)}}]}
    ]});
    assert!(matches!(
        save(&mut wiki, page, "Plan", doc.clone()),
        Answer::Data(_)
    ));
    assert!(matches!(
        save(&mut wiki, page, "Plan", doc.clone()),
        Answer::Data(_)
    ));
    wiki.publish(page, "Plan", doc);
    let seen = wiki.props(&format!("/pages/{page}"));
    assert_eq!(seen["attachments"].as_array().map(Vec::len), Some(1));
    assert_eq!(seen["images"][0]["src"], format!("upload:{}", real.id));
    wiki.app
        .stand_ins()
        .attach("evil.png", "image/png", b"<script>alert(1)</script>");
    let Answer::Page(export) = wiki.get(&format!("/pages/{page}/export")) else {
        panic!("an export is shown");
    };
    let html = export.files.iter().find(|file| file.key == "html");
    let blob = html.expect("the web page").blob.clone();
    let held = wiki.app.stand_ins();
    let text = String::from_utf8(held.blob(&blob).expect("stored").0.to_vec()).unwrap();
    assert!(text.contains("<img src=\"data:image/png;base64,"));
    drop(held);
    wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    let seen = wiki.props(&format!("/pages/{page}"));
    assert_eq!(seen["attachments"][1]["picture"], false);
    let id = seen["attachments"][0]["id"].clone();
    wiki.grant("TEAM", "user", "2", "comment");
    assert_eq!(
        wiki.ben().delete(&format!("/attachments/{id}")),
        Answer::Denied
    );
    assert_eq!(
        wiki.ada().delete(&format!("/attachments/{id}")),
        Answer::Done
    );
}

#[test]
fn a_page_says_when_others_changed_it_since_the_last_visit() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let page = wiki.page(space, None, "Plan", "one");
    let path = format!("/pages/{page}");
    let news = |wiki: &mut Wiki| wiki.props(&path)["page"]["news_since"].clone();
    assert_eq!(news(wiki.ben()), Value::Null);
    wiki.ada().publish(page, "Plan", text("two"));
    assert_eq!(news(wiki.ada()), Value::Null);
    assert_eq!(news(wiki.ben()), 1);
    assert_eq!(news(wiki.ben()), Value::Null);
}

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
