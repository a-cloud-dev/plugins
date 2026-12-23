mod kit;

use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use kit::{Wiki, is_refused, mention, text, titles};

fn person(id: &str) -> Value {
    json!({"kind": "user", "id": id})
}

fn restrict(wiki: &mut Wiki, page: i64, input: Value) -> Answer {
    wiki.put(&format!("/pages/{page}/restrictions"), input)
}

fn open_team(wiki: &mut Wiki) -> i64 {
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "edit");
    space
}

#[test]
fn a_view_restriction_hides_the_page_and_everything_below_it() {
    let mut wiki = Wiki::start();
    let space = open_team(&mut wiki);
    let page = wiki.page(space, None, "Salaries", "harbour");
    let child = wiki.page(space, Some(page), "Details", "harbour");
    let input = json!({"view": [person("2")]});
    assert_eq!(restrict(&mut wiki, page, input), Answer::Done);
    let later = wiki.page(space, Some(child), "Later", "harbour");
    assert_eq!(wiki.ben().found("q=harbour").len(), 3);
    let cleo = wiki.cleo();
    for id in [page, child, later] {
        assert!(cleo.is_closed(id));
    }
    assert!(cleo.found("q=harbour").is_empty());
    assert_eq!(
        titles(&cleo.props("/spaces/TEAM/pages")["frame"]["tree"]),
        ["Home"]
    );
    assert_eq!(
        cleo.put(&format!("/pages/{page}/open"), json!({})),
        Answer::NotFound
    );
    assert!(!titles(&cleo.props("/")["news"]).contains(&"Later".to_owned()));
    let entry = wiki.app.stand_ins().search[&later.to_string()].clone();
    assert_eq!(entry.about.len(), 2);
}

#[test]
fn an_edit_restriction_lets_others_read_and_comment_but_not_change() {
    let mut wiki = Wiki::start();
    let space = open_team(&mut wiki);
    let page = wiki.page(space, None, "Policy", "x");
    let below = wiki.page(space, Some(page), "Details", "y");
    let input = json!({"edit": [{"kind": "group", "id": "20"}]});
    assert_eq!(restrict(&mut wiki, page, input), Answer::Done);
    let edit = format!("/pages/{page}/edit");
    assert!(matches!(wiki.ben().get(&edit), Answer::Page(_)));
    assert_eq!(wiki.cleo().get(&edit), Answer::Denied);
    assert_eq!(wiki.get(&format!("/pages/{below}/edit")), Answer::Denied);
    assert_eq!(
        wiki.props(&format!("/pages/{page}"))["page"]["role"],
        "comment"
    );
    let comment = json!({"body": text("why?")});
    let answer = wiki.post(&format!("/pages/{page}/comments"), comment);
    assert_eq!(answer, Answer::Done);
    assert_eq!(restrict(&mut wiki, page, json!({})), Answer::Denied);
}

#[test]
fn who_restricts_keeps_access_and_an_admin_can_always_lift_it() {
    let mut wiki = Wiki::start();
    let space = open_team(&mut wiki);
    let page = wiki.page(space, None, "Notes", "x");
    assert_eq!(
        restrict(wiki.ben(), page, json!({"view": [person("3")]})),
        Answer::Done
    );
    let path = format!("/pages/{page}");
    assert!(matches!(wiki.ben().get(&path), Answer::Page(_)));
    let shown = wiki.ada().data(&format!("{path}/restrictions"));
    assert_eq!(shown["view"].as_array().map(Vec::len), Some(2));
    assert_eq!(restrict(&mut wiki, page, json!({})), Answer::Done);
    assert_eq!(wiki.props(&path)["page"]["restricted"], false);
    assert!(matches!(wiki.cleo().get(&path), Answer::Page(_)));
}

#[test]
fn moving_a_page_changes_what_it_inherits() {
    let mut wiki = Wiki::start();
    let space = open_team(&mut wiki);
    let secret = wiki.page(space, None, "Secret", "x");
    let page = wiki.page(space, None, "Plan", "x");
    restrict(&mut wiki, secret, json!({"view": [person("2")]}));
    let path = format!("/pages/{page}");
    wiki.post(
        &format!("{path}/move"),
        json!({"space": space, "parent": secret}),
    );
    assert!(wiki.cleo().is_closed(page));
    let from = wiki.ada().data(&format!("{path}/restrictions"))["inherited"].clone();
    assert_eq!(titles(&from), ["Secret"]);
    wiki.post(&format!("{path}/move"), json!({"space": space}));
    assert!(matches!(wiki.cleo().get(&path), Answer::Page(_)));
}

#[test]
fn comments_form_threads_that_are_resolved_and_reopened() {
    let mut wiki = Wiki::start();
    let space = open_team(&mut wiki);
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}");
    wiki.notified();
    let first = json!({"body": text("Is this right?"), "quote": "x"});
    assert_eq!(
        wiki.ben().post(&format!("{path}/comments"), first),
        Answer::Done
    );
    assert_eq!(
        wiki.notified(),
        [("comment".to_owned(), vec!["1".to_owned()])]
    );
    let id = wiki.props(&path)["comments"][0]["id"].as_i64().unwrap();
    let reply = json!({"body": text("Yes"), "parent": id});
    assert_eq!(
        wiki.cleo().post(&format!("{path}/comments"), reply),
        Answer::Done
    );
    assert_eq!(wiki.notified()[0].1, ["1", "2"]);
    let seen = wiki.props(&path)["comments"].clone();
    let answer_id = seen[1]["id"].as_i64().unwrap();
    assert_eq!(
        (&seen[0]["quote"], &seen[1]["parent"]),
        (&json!("x"), &json!(id))
    );
    let nested = json!({"body": text("no"), "parent": answer_id});
    assert_eq!(
        wiki.post(&format!("{path}/comments"), nested),
        Answer::NotFound
    );
    let resolved = |on: bool| json!({"on": on});
    assert_eq!(
        wiki.put(&format!("/comments/{id}/resolved"), resolved(true)),
        Answer::Done
    );
    assert_eq!(wiki.props(&path)["comments"][0]["resolved_by"], "Cleo Diaz");
    assert!(is_refused(&wiki.put(
        &format!("/comments/{answer_id}/resolved"),
        resolved(true)
    )));
    assert_eq!(
        wiki.put(&format!("/comments/{id}/resolved"), resolved(false)),
        Answer::Done
    );
}

#[test]
fn comments_are_changed_by_their_author_and_deleted_by_an_admin_too() {
    let mut wiki = Wiki::start();
    let space = open_team(&mut wiki);
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}");
    wiki.ben()
        .post(&format!("{path}/comments"), json!({"body": text("one")}));
    let id = wiki.props(&path)["comments"][0]["id"].as_i64().unwrap();
    let new = json!({"body": text("two")});
    let comment = format!("/comments/{id}");
    assert_eq!(wiki.cleo().put(&comment, new.clone()), Answer::Denied);
    assert_eq!(wiki.cleo().delete(&comment), Answer::Denied);
    assert_eq!(wiki.ben().put(&comment, new), Answer::Done);
    assert!(is_refused(
        &wiki.ben().put(&comment, json!({"body": text(" ")}))
    ));
    assert_eq!(wiki.props(&path)["comments"][0]["edited"], true);
    assert_eq!(wiki.ada().delete(&comment), Answer::Done);
    wiki.grant("TEAM", "user", "2", "none");
    assert_eq!(wiki.ben().delete(&comment), Answer::NotFound);
}

#[test]
fn whoever_reads_a_comment_can_react_to_it() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}");
    wiki.post(&format!("{path}/comments"), json!({"body": text("one")}));
    let id = wiki.props(&path)["comments"][0]["id"].as_i64().unwrap();
    let at = format!("/comments/{id}/reaction");
    let like = |on: bool| json!({"emoji": "👍", "on": on});
    assert_eq!(wiki.ada().put(&at, like(true)), Answer::Done);
    assert_eq!(wiki.ben().put(&at, like(true)), Answer::Done);
    assert_eq!(wiki.ben().put(&at, like(true)), Answer::Done);
    let other = json!({"emoji": "x", "on": true});
    assert!(is_refused(&wiki.ben().put(&at, other)));
    assert_eq!(wiki.cleo().put(&at, like(true)), Answer::NotFound);
    let seen = |wiki: &mut Wiki| wiki.props(&path)["comments"][0]["reactions"].clone();
    let both = json!([{"emoji": "👍", "count": 2, "mine": true}]);
    assert_eq!(seen(wiki.ben()), both);
    assert_eq!(wiki.ben().put(&at, like(false)), Answer::Done);
    let one = json!([{"emoji": "👍", "count": 1, "mine": false}]);
    assert_eq!(seen(wiki.ben()), one);
    wiki.ada().grant("TEAM", "user", "2", "none");
    assert_eq!(wiki.ben().put(&at, like(true)), Answer::NotFound);
}

#[test]
fn whoever_is_in_through_everyone_is_told_and_finds_pages_like_the_others() {
    let mut wiki = Wiki::start();
    let space = wiki.space("open", json!({"default_role": "view"}));
    let page = wiki.page(space, None, "Plan", "x");
    let on = json!({"on": true});
    wiki.cleo().put("/spaces/OPEN/marks/watch", on);
    wiki.notified();
    wiki.ada().publish(page, "Plan", mention(2));
    let told = [
        ("mention".to_owned(), vec!["2".to_owned()]),
        ("changed".to_owned(), vec!["3".to_owned()]),
    ];
    assert_eq!(wiki.notified(), told);
    let entry = page.to_string();
    assert!(wiki.app.stand_ins().finds("3", &entry));
    let closed = json!({"party": {"kind": "everyone", "id": ""}, "role": null});
    assert_eq!(wiki.ada().put("/spaces/OPEN/grants", closed), Answer::Done);
    assert!(!wiki.app.stand_ins().finds("3", &entry));
    wiki.publish(page, "Plan", mention(2));
    assert!(wiki.notified().is_empty());
    assert!(wiki.cleo().is_closed(page));
}
