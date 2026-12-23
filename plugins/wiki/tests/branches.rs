use crate::kit::{Wiki, is_refused, save, text, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn team(wiki: &mut Wiki) -> i64 {
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "edit");
    space
}

fn only(wiki: &mut Wiki, page: i64, person: &str) {
    let input = json!({"view": [{"kind": "user", "id": person}]});
    let answer = wiki.put(&format!("/pages/{page}/restrictions"), input);
    assert_eq!(answer, Answer::Done);
}

fn state(wiki: &mut Wiki, page: i64, target: &str) -> Answer {
    wiki.put(&format!("/pages/{page}/state"), json!({"state": target}))
}

#[test]
fn nobody_takes_hidden_pages_along() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let top = wiki.page(space, None, "Top", "x");
    let secret = wiki.page(space, Some(top), "Secret", "x");
    only(&mut wiki, secret, "3");
    wiki.ben().post("/personal", json!({}));
    let own = wiki.props("/spaces")["found"][0]["id"].clone();
    let moved = wiki.post(&format!("/pages/{top}/move"), json!({"space": own}));
    assert!(is_refused(&moved));
    assert!(is_refused(&state(&mut wiki, top, "trashed")));
    assert_eq!(
        wiki.get(&format!("/pages/{secret}/history")),
        Answer::NotFound
    );
    let tree = wiki.props("/spaces/TEAM/pages")["frame"]["tree"].clone();
    let row = tree.as_array().unwrap().iter().find(|row| row["id"] == top);
    assert_eq!(row.unwrap()["children"], false);
    assert_eq!(state(wiki.ada(), top, "trashed"), Answer::Done);
    let list = wiki.ben().props("/spaces/TEAM/trash");
    assert_eq!(list["trashed"][0]["below"], 0);
    assert!(is_refused(&wiki.delete(&format!("/pages/{top}"))));
    wiki.ada().delete(&format!("/pages/{top}"));
    assert!(wiki.is_closed(secret));
}

#[test]
fn a_page_never_comes_back_without_the_restriction_from_above() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let top = wiki.page(space, None, "Staff", "x");
    let child = wiki.page(space, Some(top), "Salaries", "x");
    only(&mut wiki, top, "2");
    assert_eq!(state(&mut wiki, child, "archived"), Answer::Done);
    assert_eq!(state(&mut wiki, top, "trashed"), Answer::Done);
    assert!(is_refused(&state(&mut wiki, child, "current")));
    assert_eq!(state(&mut wiki, child, "trashed"), Answer::Done);
    assert!(wiki.cleo().is_closed(child));
    assert_eq!(state(wiki.ada(), top, "current"), Answer::Done);
    assert_eq!(state(&mut wiki, child, "current"), Answer::Done);
    assert!(wiki.cleo().is_closed(child));
}

#[test]
fn archived_pages_are_not_deleted_with_the_page_above() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let top = wiki.page(space, None, "Top", "x");
    let kept = wiki.page(space, Some(top), "Kept", "x");
    state(&mut wiki, kept, "archived");
    state(&mut wiki, top, "trashed");
    assert!(is_refused(&wiki.delete(&format!("/pages/{top}"))));
    assert_eq!(state(&mut wiki, kept, "current"), Answer::Done);
    wiki.delete(&format!("/pages/{top}"));
    assert!(wiki.is_closed(top));
    assert!(matches!(
        wiki.get(&format!("/pages/{kept}")),
        Answer::Page(_)
    ));
}

#[test]
fn an_archived_space_is_for_reading_only() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let page = wiki.page(space, None, "Plan", "x");
    let trashed = wiki.page(space, None, "Old", "x");
    state(&mut wiki, trashed, "trashed");
    wiki.put("/spaces/TEAM/archived", json!({"on": true}));
    assert!(is_refused(&state(&mut wiki, page, "trashed")));
    assert!(is_refused(&wiki.delete(&format!("/pages/{trashed}"))));
    let note = json!({"body": text("hello")});
    assert!(is_refused(
        &wiki.post(&format!("/pages/{page}/comments"), note)
    ));
    let template = json!({"title": "Mine", "description": ""});
    assert!(is_refused(
        &wiki.post(&format!("/pages/{page}/template"), template)
    ));
    assert!(matches!(
        wiki.get(&format!("/pages/{page}")),
        Answer::Page(_)
    ));
}

#[test]
fn an_own_draft_from_before_stays_readable_until_it_is_deleted() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let page = wiki.page(space, None, "Plan", "one");
    wiki.ben().publish(page, "Plan", text("two"));
    let late = json!({"title": "Plan", "doc": text("one more"), "base": 1});
    wiki.ada().put(&format!("/pages/{page}/draft"), late);
    let edit = wiki.props(&format!("/pages/{page}/edit"));
    assert_eq!(edit["draft"]["doc"], text("two"));
    assert_eq!(edit["old"]["doc"], text("one more"));
    let back = format!("/pages/{page}/versions/1/restore");
    assert!(!is_refused(&wiki.post(&back, json!({}))));
    let edit = wiki.props(&format!("/pages/{page}/edit"));
    assert_eq!(edit["draft"]["doc"], text("one"));
    assert_eq!(edit["draft"]["version"], 3);
    assert_eq!(edit["old"]["doc"], text("one more"));
    wiki.delete(&format!("/pages/{page}/draft/old"));
    let edit = wiki.props(&format!("/pages/{page}/edit"));
    assert_eq!(edit["old"], json!(null));
}

#[test]
fn many_long_comments_never_close_a_page() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}/comments");
    let huge: Vec<Value> = (0..3000).map(|_| json!({"type": "paragraph"})).collect();
    let mut body = text("x");
    body["content"].as_array_mut().unwrap().extend(huge);
    assert!(is_refused(&wiki.post(&path, json!({"body": body}))));
    for at in 0..60 {
        let long = format!("{at} {}", "ä".repeat(9_900));
        assert_eq!(wiki.post(&path, json!({"body": text(&long)})), Answer::Done);
    }
    let seen = wiki.props(&format!("/pages/{page}"));
    let shown = seen["comments"].as_array().unwrap();
    assert!(shown.len() > 10 && shown.len() < 60);
    assert_eq!(seen["comments_cut"], true);
    let last = shown.last().unwrap()["body"].to_string();
    assert!(last.contains("59 ää"));
}

#[test]
fn a_note_on_a_private_page_tells_nobody() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let page = wiki.draft(space, None, "Surprise");
    save(&mut wiki, page, "Surprise", text("x"));
    let body = json!({"body": crate::kit::mention(2)});
    wiki.post(&format!("/pages/{page}/comments"), body);
    assert!(wiki.notified().is_empty());
}

#[test]
fn a_big_space_is_exported_in_parts_and_erased_with_all_its_files() {
    let mut wiki = Wiki::start();
    let space = team(&mut wiki);
    let first = wiki.page(space, None, "Page 0", "x");
    for at in 1..203 {
        wiki.page(space, None, &format!("Page {at}"), "x");
    }
    let one = wiki.props("/spaces/TEAM/export/1");
    assert_eq!((&one["parts"], &one["pages"]), (&json!(2), &json!(200)));
    let two = wiki.props("/spaces/TEAM/export/2");
    assert_eq!((&two["part"], &two["pages"]), (&json!(2), &json!(4)));
    assert_eq!(wiki.found("under=0").len(), 0);
    let hit = titles(&wiki.props("/search?q=page&titles=yes")["hits"]);
    assert_eq!(hit.len(), 50);
    wiki.put("/spaces/TEAM/archived", json!({"on": true}));
    let answer = wiki.app.visit(
        acloud::http::Method::Delete,
        "/spaces/TEAM",
        &json!({"key": "TEAM"}),
    );
    assert_eq!(answer, Answer::Redirect("/spaces".to_owned()));
    assert!(wiki.is_closed(first));
    wiki.app.run_jobs().unwrap();
    assert!(!wiki.app.stand_ins().search.contains_key(&first.to_string()));
}
