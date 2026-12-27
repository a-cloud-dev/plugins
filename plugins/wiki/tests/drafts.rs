use crate::kit::{Wiki, is_refused, mention, text, titles};
use acloud::db::statement;
use acloud::pages::Answer;
use acloud::prelude::*;
use acloud::serde_json::{Value, from_str, json};
use wiki::rooms::Room;
use wiki::tables::{Draft, VersionAuthor};

fn change(wiki: &mut Wiki, page: i64, words: &str) {
    let draft = json!({"title": "Plan", "doc": text(words), "base": 1, "force": true});
    let saved = wiki.put(&format!("/pages/{page}/draft"), draft);
    assert!(matches!(saved, Answer::Data(_)));
}

#[test]
fn a_discarded_draft_comes_back_for_a_day() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(space, None, "Plan", "x");
    let (path, back) = (
        format!("/pages/{page}"),
        format!("/pages/{page}/draft/back"),
    );
    assert_eq!(wiki.post(&back, json!({})), Answer::NotFound);
    change(&mut wiki, page, "much work");
    wiki.delete(&format!("{path}/draft"));
    assert_eq!(wiki.props(&path)["page"]["draft"], false);
    assert_eq!(wiki.props("/")["drafts"], json!([]));
    let edit = wiki.props(&format!("{path}/edit"));
    assert_eq!(edit["draft"]["doc"], text("x"));
    assert!(wiki.props(&format!("{path}/history"))["discarded"].is_string());
    let others = wiki.ben().props(&format!("{path}/edit"));
    assert_eq!(others["others"], json!([]));
    assert_eq!(wiki.post(&back, json!({})), Answer::NotFound);
    let to_editor = Answer::Redirect(format!("{path}/edit"));
    assert_eq!(wiki.ada().post(&back, json!({})), to_editor);
    let edit = wiki.props(&format!("{path}/edit"));
    assert_eq!(edit["draft"]["doc"], text("much work"));
    wiki.delete(&format!("{path}/draft"));
    let old = Timestamp::now().minus(std::time::Duration::from_secs(90_000));
    let aged = wiki.app.run(|| {
        statement("UPDATE draft SET discarded_at = $1")
            .bind(old)
            .execute()
    });
    assert_eq!(aged.expect("the draft is changed"), 1);
    assert_eq!(wiki.post(&back, json!({})), Answer::NotFound);
    wiki.app
        .run_job("forget_drafts", "null")
        .expect("the job runs");
    assert_eq!(
        wiki.app.run(|| Draft::query().count()).expect("a number"),
        0
    );
}

#[test]
fn a_new_draft_does_not_mix_with_the_discarded_one() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    change(&mut wiki, page, "first try");
    wiki.delete(&format!("/pages/{page}/draft"));
    wiki.publish(page, "Plan", text("y"));
    change(&mut wiki, page, "second try");
    let edit = wiki.props(&format!("/pages/{page}/edit"));
    assert_eq!(edit["old"]["doc"], text("second try"));
    let history = wiki.props(&format!("/pages/{page}/history"));
    assert_eq!(history["discarded"], Value::Null);
}

#[test]
fn a_version_names_everyone_who_wrote_in_it() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "edit");
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}");
    for person in ["ben", "cleo", "ada"] {
        match person {
            "ben" => wiki.ben(),
            "cleo" => wiki.cleo(),
            _ => wiki.ada(),
        };
        wiki.put(&format!("{path}/marks/watch"), json!({"on": true}));
        wiki.props(&path);
    }
    let room = wiki.props(&format!("{path}/edit"))["room"].as_i64();
    let room = room.expect("a room");
    wiki.ben().props(&format!("{path}/edit"));
    wiki.cleo().props(&format!("{path}/edit"));
    wiki.app
        .stand_ins()
        .page_stored(&Room::item(room), "3", "by three");
    let written = json!({"room": room, "doc": mention(2)});
    wiki.put(&format!("{path}/room"), written);
    wiki.notified();
    wiki.ada()
        .post(&format!("{path}/room/publish"), json!({"room": room}));
    assert_eq!(
        wiki.notified(),
        [("mention".to_owned(), vec!["2".to_owned()])]
    );
    let latest = wiki.props(&format!("{path}/history"))["versions"][0].clone();
    assert_eq!(latest["author"]["name"], "Ada Berg");
    let with = latest["with"].as_array().expect("a list");
    assert_eq!(with.len(), 2);
    assert_eq!(wiki.props(&path)["page"]["with"][1]["name"], "Cleo Diaz");
    let count = wiki.app.run(|| VersionAuthor::query().count());
    assert_eq!(count.expect("a number"), 2);
    let news = wiki.ada().props("/");
    assert_eq!(titles(&news["feed"]), Vec::<&str>::new());
}

#[test]
fn a_page_that_can_no_longer_be_edited_is_shown_instead() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let (shown, edit) = (format!("/pages/{page}"), format!("/pages/{page}/edit"));
    for state in ["trashed", "archived"] {
        wiki.put(&format!("/pages/{page}/state"), json!({"state": state}));
        assert_eq!(wiki.get(&edit), Answer::Redirect(shown.clone()));
        assert_eq!(wiki.props(&shown)["page"]["state"], state);
        wiki.put(&format!("/pages/{page}/state"), json!({"state": "current"}));
    }
    wiki.put("/spaces/TEAM/archived", json!({"on": true}));
    assert_eq!(wiki.get(&edit), Answer::Redirect(shown));
    assert_eq!(wiki.ben().get(&edit), Answer::NotFound);
}

#[test]
fn an_older_window_never_replaces_a_newer_draft_silently() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}/draft");
    let send = |wiki: &mut Wiki, words: &str, since: Value| {
        let draft = json!({"title": "Plan", "doc": text(words), "since": since});
        wiki.put(&path, draft)
    };
    let since = |answer: &Answer| match answer {
        Answer::Data(held) => from_str::<Value>(held).expect("JSON")["saved_at"].clone(),
        other => panic!("not saved: {other:?}"),
    };
    let first = since(&send(&mut wiki, "one", Value::Null));
    let second = since(&send(&mut wiki, "one two", first.clone()));
    let Answer::Invalid(errors) = send(&mut wiki, "one three", first) else {
        panic!("the older window won");
    };
    assert!(format!("{errors:?}").contains("newer"));
    assert!(matches!(
        send(&mut wiki, "one two", Value::Null),
        Answer::Data(_)
    ));
    assert!(is_refused(&send(&mut wiki, "one four", second)));
    let force = json!({"title": "Plan", "doc": text("mine"), "force": true});
    assert!(matches!(wiki.put(&path, force), Answer::Data(_)));
}
