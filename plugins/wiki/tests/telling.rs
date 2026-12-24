use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Wiki, is_refused};

fn share(wiki: &mut Wiki, page: i64, people: &[&str], words: &str) -> Answer {
    let input = json!({"people": people, "words": words});
    wiki.post(&format!("/pages/{page}/share"), input)
}

fn words_sent(wiki: &mut Wiki) -> Vec<Value> {
    let mut held = wiki.app.stand_ins();
    let sent = held.notifications.drain(..);
    sent.map(|(people, note)| json!([note.kind, people, note.path, note.arguments]))
        .collect()
}

#[test]
fn a_page_is_shared_with_a_few_words() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let page = wiki.page(space, None, "Tide table", "x");
    words_sent(&mut wiki);
    let sent = share(wiki.ben(), page, &["1", "2"], " Look at\nMonday ");
    assert_eq!(sent, Answer::Done);
    let told = words_sent(&mut wiki);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0][0], "note");
    assert_eq!(told[0][1], json!(["1"]));
    assert_eq!(told[0][2], format!("/pages/{page}"));
    assert!(told[0][3].to_string().contains("Look at Monday"));
    share(wiki.ada(), page, &["2"], "  ");
    assert_eq!(words_sent(&mut wiki)[0][0], "shared");
    assert!(is_refused(&share(&mut wiki, page, &["1"], "")));
    assert!(is_refused(&share(&mut wiki, page, &[], "")));
}

#[test]
fn nobody_is_told_of_a_page_that_one_of_them_may_not_see() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    let page = wiki.page(space, None, "Salaries", "x");
    words_sent(&mut wiki);
    let Answer::Invalid(why) = share(&mut wiki, page, &["2", "3"], "") else {
        panic!("one of them may not see it");
    };
    let why = format!("{why:?}");
    assert!(why.contains("Cleo") && !why.contains("Ben"), "{why}");
    assert!(words_sent(&mut wiki).is_empty());
    let closed = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.put(&format!("/pages/{page}/restrictions"), closed);
    assert!(is_refused(&share(&mut wiki, page, &["2"], "")));
    let from_outside = share(wiki.ben(), page, &["1"], "");
    assert!(!matches!(from_outside, Answer::Done));
    let draft = wiki.ada().draft(space, None, "Plan");
    assert!(is_refused(&share(&mut wiki, draft, &["2"], "")));
    assert!(words_sent(&mut wiki).is_empty());
}

#[test]
fn a_page_goes_to_another_owner_with_all_that_comes_with_it() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "view");
    let page = wiki.page(space, None, "Tide table", "x");
    let theirs = wiki.ben().page(space, None, "Berths", "y");
    let path = format!("/pages/{page}");
    let owner = format!("{path}/owner");
    assert_eq!(wiki.put(&owner, json!({"person": "2"})), Answer::Denied);
    let closed = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.ada().put(&format!("{path}/restrictions"), closed);
    assert!(wiki.ben().is_closed(page));
    assert!(is_refused(&wiki.ada().put(&owner, json!({"person": "3"}))));
    words_sent(&mut wiki);
    assert_eq!(wiki.put(&owner, json!({"person": "2"})), Answer::Done);
    assert_eq!(words_sent(&mut wiki)[0][0], "owner");
    assert_eq!(wiki.ben().props(&path)["page"]["owner"]["id"], "2");
    assert_eq!(wiki.found("q=tide").len(), 1);
    let remark = json!({"body": crate::kit::text("Is it right?")});
    wiki.ada().post(&format!("{path}/comments"), remark);
    let told = words_sent(&mut wiki);
    assert_eq!(
        (&told[0][0], &told[0][1]),
        (&json!("comment"), &json!(["2"]))
    );
    wiki.ben();
    let given = format!("/pages/{theirs}/owner");
    assert_eq!(wiki.ada().put(&given, json!({"person": "1"})), Answer::Done);
    assert_eq!(wiki.put(&given, json!({"person": "2"})), Answer::Done);
    let draft = wiki.draft(space, None, "Plan");
    let input = json!({"person": "2"});
    assert!(is_refused(
        &wiki.put(&format!("/pages/{draft}/owner"), input)
    ));
}

#[test]
fn whoever_edits_a_page_sees_who_watches_it_and_changes_that() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    wiki.grant("TEAM", "user", "3", "view");
    let page = wiki.page(space, None, "Tide table", "x");
    let path = format!("/pages/{page}/watchers");
    wiki.cleo()
        .put("/spaces/TEAM/marks/watch", json!({"on": true}));
    assert_eq!(wiki.get(&path), Answer::Denied);
    let on = json!({"person": "2", "on": true});
    assert_eq!(wiki.put(&path, on.clone()), Answer::Denied);
    words_sent(&mut wiki);
    assert_eq!(wiki.ada().put(&path, on.clone()), Answer::Done);
    let told = words_sent(&mut wiki);
    assert_eq!(
        (&told[0][0], &told[0][1]),
        (&json!("watching"), &json!(["2"]))
    );
    assert_eq!(wiki.put(&path, on), Answer::Done);
    assert!(words_sent(&mut wiki).is_empty());
    let found = wiki.ben().data(&path);
    assert_eq!(found["page"][0]["id"], "2");
    assert_eq!(found["space"][0]["id"], "3");
    let closed = json!({"view": [{"kind": "user", "id": "2"}], "edit": []});
    wiki.put(&format!("/pages/{page}/restrictions"), closed);
    assert_eq!(wiki.ada().data(&path)["space"], json!([]));
    let blind = json!({"person": "3", "on": true});
    assert!(is_refused(&wiki.put(&path, blind)));
    let to = |person: &str| json!({"people": [person], "words": ""});
    let share = format!("/pages/{page}/share");
    assert_eq!(
        wiki.put(&path, json!({"person": "2", "on": false})),
        Answer::Done
    );
    assert_eq!(wiki.post(&share, to("2")), Answer::Done);
    assert!(is_refused(&wiki.post(&share, to("3"))));
    assert_eq!(wiki.data(&path)["page"], json!([]));
}
