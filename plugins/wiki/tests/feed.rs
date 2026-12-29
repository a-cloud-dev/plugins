use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Wiki, text, titles};

fn feed(wiki: &mut Wiki, show: &str) -> Vec<String> {
    wiki.titles(&format!("/?show={show}"), "feed")
}

#[test]
fn following_somebody_shows_their_pages_and_tells_of_new_ones() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let on = json!({"on": true});
    assert_eq!(wiki.ben().put("/following/1", on.clone()), Answer::Done);
    assert_eq!(wiki.ben().put("/following/1", on), Answer::Done);
    let plan = wiki.ada().page(space, None, "Plan", "one");
    let told = ("added".to_owned(), vec!["2".to_owned()]);
    assert_eq!(wiki.notified(), [told]);
    wiki.ada().publish(plan, "Plan", text("two"));
    assert!(wiki.notified().is_empty());
    wiki.cleo().page(space, None, "Other", "one");

    let shown = wiki.ben().props("/?show=following");
    assert_eq!(shown["followed"], json!([{"id": "1", "name": "Ada Berg"}]));
    let found = titles(&shown["feed"]);
    assert!(found.contains(&"Plan".to_owned()) && !found.contains(&"Other".to_owned()));
    let page = format!("/pages/{plan}");
    assert_eq!(wiki.ben().props(&page)["page"]["following"], true);
    assert_eq!(wiki.cleo().props(&page)["page"]["following"], false);
    assert_eq!(wiki.ada().props(&page)["page"]["following"], Value::Null);

    let off = json!({"on": false});
    assert_eq!(wiki.ben().put("/following/1", off), Answer::Done);
    assert!(feed(wiki.ben(), "following").is_empty());
}

#[test]
fn nobody_follows_themselves_or_people_who_do_not_exist() {
    let mut wiki = Wiki::start();
    for person in ["1", "99"] {
        let answer = wiki.put(&format!("/following/{person}"), json!({"on": true}));
        assert_eq!(answer, Answer::NotFound);
    }
}

#[test]
fn popular_pages_come_by_reactions_and_comments_and_never_by_who_read_them() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "comment"}));
    let read = wiki.page(space, None, "Read", "one");
    let loved = wiki.page(space, None, "Loved", "one");
    let known = wiki.page(space, None, "Known", "one");
    let hidden = wiki.space("board", json!({}));
    wiki.grant("BOARD", "user", "2", "comment");
    let secret = wiki.page(hidden, None, "Secret", "one");
    let say = |wiki: &mut Wiki, page: i64| {
        let words = json!({"body": text("fine"), "parent": null});
        let answer = wiki.post(&format!("/pages/{page}/comments"), words);
        assert_eq!(answer, Answer::Done);
    };
    let like = |wiki: &mut Wiki, page: i64| {
        let input = json!({"sign": "👍", "given": true});
        let answer = wiki.put(&format!("/pages/{page}/reaction"), input);
        assert_eq!(answer, Answer::Done);
    };
    say(wiki.ada(), read);
    for _ in 0..2 {
        wiki.ben().props(&format!("/pages/{read}"));
        wiki.cleo().props(&format!("/pages/{read}"));
    }
    like(wiki.ben(), loved);
    say(wiki.cleo(), loved);
    say(wiki.ben(), known);
    say(wiki.ben(), known);
    like(wiki.ben(), secret);

    assert_eq!(feed(wiki.cleo(), "popular"), ["Loved", "Known"]);
    assert_eq!(feed(wiki.ben(), "popular"), ["Loved", "Secret", "Known"]);
    wiki.ada().grant("BOARD", "user", "2", "none");
    assert_eq!(feed(wiki.ben(), "popular"), ["Loved", "Known"]);
}

#[test]
fn the_lists_of_ones_own_pages_go_on_to_the_end() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    for number in 0..60 {
        let page = wiki.page(space, None, &format!("Quay {number}"), "x");
        wiki.put(&format!("/pages/{page}/marks/star"), json!({"on": true}));
        wiki.draft(space, None, &format!("Plan {number}"));
    }
    for kind in ["created", "starred", "drafts"] {
        let first = wiki.props(&format!("/mine?show={kind}"));
        assert_eq!(titles(&first["pages"]).len(), 50, "{kind}");
        assert_eq!(first["part"]["total"], 60, "{kind}");
        let all = wiki.props(&format!("/mine?show={kind}&page=1"));
        assert_eq!(titles(&all["pages"]).len(), 10, "{kind}");
        assert_eq!(all["part"]["from"], 51, "{kind}");
    }
    assert_eq!(titles(&wiki.props("/")["drafts"]).len(), 9);
    for kind in ["created", "starred", "drafts", "visited"] {
        let others = wiki.ben().props(&format!("/mine?show={kind}"));
        assert_eq!(others["pages"], json!([]), "{kind}");
    }
}

#[test]
fn a_page_leaves_the_own_lists_when_the_right_is_gone() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Quay", "x");
    wiki.grant("TEAM", "user", "2", "view");
    wiki.ben().get(&format!("/pages/{page}"));
    wiki.put(&format!("/pages/{page}/marks/star"), json!({"on": true}));
    assert_eq!(titles(&wiki.props("/mine")["pages"]), ["Quay"]);
    let only_ada = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.ada()
        .put(&format!("/pages/{page}/restrictions"), only_ada);
    for kind in ["visited", "starred"] {
        let left = wiki.ben().props(&format!("/mine?show={kind}"));
        assert_eq!(left["pages"], json!([]), "{kind}");
    }
}
