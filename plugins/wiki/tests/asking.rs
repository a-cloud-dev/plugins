use crate::kit::{Wiki, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn ask(wiki: &mut Wiki, page: i64) -> Answer {
    let path = format!("/pages/{page}/ask");
    let answer = wiki.post(&path, json!({"words": "For the audit"}));
    wiki.app.run_jobs().expect("the deciders are told");
    answer
}

fn asks(wiki: &mut Wiki, page: i64) -> Vec<Value> {
    let shown = wiki.props(&format!("/pages/{page}"));
    shown["asks"].as_array().expect("a list").clone()
}

fn limit(wiki: &mut Wiki, page: i64, people: &[&str]) {
    let view: Vec<Value> = people
        .iter()
        .map(|id| json!({"kind": "user", "id": id}))
        .collect();
    let path = format!("/pages/{page}/restrictions");
    let answer = wiki.put(&path, json!({"view": view, "edit": []}));
    assert_eq!(answer, Answer::Done);
}

#[test]
fn a_locked_page_looks_like_one_that_does_not_exist() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Salaries", "x");
    let draft = wiki.draft(space, None, "Plan");
    wiki.notified();
    for id in [page, draft, 9_999] {
        assert!(wiki.ben().is_closed(id));
        let mut shown = wiki.props(&format!("/pages/{id}"));
        shown["id"] = json!(0);
        let mut nothing = wiki.props("/pages/8888");
        nothing["id"] = json!(0);
        assert_eq!(shown, nothing);
        assert_eq!(ask(&mut wiki, id), Answer::Done);
    }
    let told = [("asks".to_owned(), vec!["1".to_owned()])];
    assert_eq!(wiki.notified(), told);
    assert!(asks(wiki.ada(), draft).is_empty());
}

#[test]
fn an_admin_opens_the_space_to_whoever_asks() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "3", "edit");
    let page = wiki.page(space, None, "Plan", "x");
    ask(wiki.ben(), page);
    wiki.notified();
    ask(&mut wiki, page);
    assert!(wiki.notified().is_empty());
    assert!(asks(wiki.cleo(), page).is_empty());
    let waiting = asks(wiki.ada(), page);
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0]["person"], "Ben Cole");
    assert_eq!(waiting[0]["words"], "For the audit");
    assert_eq!(waiting[0]["space"], "Space team");
    let path = format!("/requests/{}", waiting[0]["id"]);
    let yes = json!({"on": true});
    assert_eq!(wiki.cleo().put(&path, yes.clone()), Answer::Denied);
    assert_eq!(wiki.ben().put(&path, yes.clone()), Answer::NotFound);
    assert!(wiki.is_closed(page));
    assert_eq!(wiki.ada().put(&path, yes), Answer::Done);
    let told = [("opened".to_owned(), vec!["2".to_owned()])];
    assert_eq!(wiki.notified(), told);
    let shown = wiki.ben().props(&format!("/pages/{page}"));
    assert_eq!(shown["page"]["role"], "view");
    assert!(asks(wiki.ada(), page).is_empty());
}

#[test]
fn a_restricted_branch_opens_where_it_was_closed() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let top = wiki.page(space, None, "Contracts", "x");
    let page = wiki.page(space, Some(top), "Crane", "x");
    limit(&mut wiki, top, &["3"]);
    limit(&mut wiki, page, &["3"]);
    ask(wiki.ben(), page);
    let waiting = asks(wiki.ada(), page);
    assert_eq!(waiting[0]["space"], Value::Null);
    assert_eq!(waiting[0]["pages"], json!(["Contracts", "Crane"]));
    let path = format!("/requests/{}", waiting[0]["id"]);
    assert_eq!(wiki.put(&path, json!({"on": true})), Answer::Done);
    assert_eq!(wiki.ben().titles("/spaces/TEAM/pages", "tree").len(), 0);
    let shown = wiki.props(&format!("/pages/{page}"));
    assert_eq!(shown["page"]["title"], "Crane");
    assert!(!wiki.cleo().is_closed(page));
    let held = wiki.ada().data(&format!("/pages/{top}/restrictions"));
    assert_eq!(held["view"].as_array().map(Vec::len), Some(3));
}

#[test]
fn a_declined_question_is_gone_and_gives_nothing() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let page = wiki.page(space, None, "Contracts", "x");
    limit(&mut wiki, page, &["3"]);
    ask(wiki.ben(), page);
    let waiting = asks(wiki.ada(), page);
    let path = format!("/requests/{}", waiting[0]["id"]);
    wiki.notified();
    assert_eq!(wiki.put(&path, json!({"on": false})), Answer::Done);
    assert!(wiki.notified().is_empty());
    assert!(asks(&mut wiki, page).is_empty());
    assert!(wiki.ben().is_closed(page));
    let names = titles(&wiki.props("/spaces/TEAM/pages")["frame"]["tree"]);
    assert!(!names.contains(&"Contracts".to_owned()));
}

#[test]
fn an_admin_who_is_not_named_in_the_restriction_opens_it_too() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    wiki.grant("TEAM", "user", "3", "admin");
    let page = wiki.page(space, None, "Contracts", "x");
    limit(&mut wiki, page, &[]);
    limit(&mut wiki, page, &["1"]);
    ask(wiki.ben(), page);
    let waiting = asks(wiki.cleo(), page);
    assert_eq!(waiting[0]["pages"], json!(["Contracts"]));
    let path = format!("/requests/{}", waiting[0]["id"]);
    assert_eq!(wiki.put(&path, json!({"on": true})), Answer::Done);
    assert!(!wiki.ben().is_closed(page));
    assert!(asks(wiki.cleo(), page).is_empty());
}
