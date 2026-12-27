use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Wiki, is_refused, mention};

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

fn let_in(wiki: &mut Wiki, page: i64, person: &str, role: &str) -> Answer {
    let input = json!({"people": [person], "words": "", "role": role});
    wiki.post(&format!("/pages/{page}/share"), input)
}

#[test]
fn whoever_runs_the_space_lets_people_in_while_sharing() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(space, None, "Tide table", "x");
    let door = format!("/pages/{page}/share/3");
    let seen = wiki.ada().data(&door);
    let expected = json!({"is_open": false, "may_open": true, "is_closed_above": false, "space": "Space team", "pages": []});
    assert_eq!(seen, expected);
    assert_eq!(wiki.ben().data(&door)["may_open"], false);
    words_sent(&mut wiki);
    assert!(is_refused(&let_in(wiki.ben(), page, "3", "view")));
    assert!(is_refused(&let_in(wiki.ada(), page, "3", "admin")));
    assert!(wiki.cleo().is_closed(page));
    assert!(words_sent(&mut wiki).is_empty());
    assert_eq!(let_in(wiki.ada(), page, "3", "comment"), Answer::Done);
    let told = words_sent(&mut wiki);
    assert_eq!(
        (&told[0][0], &told[0][1]),
        (&json!("shared"), &json!(["3"]))
    );
    let shown = wiki.cleo().props(&format!("/pages/{page}"));
    assert_eq!(shown["page"]["role"], "comment");
    assert_eq!(wiki.ada().data(&door)["is_open"], true);
    assert_eq!(let_in(wiki.ada(), page, "2", "view"), Answer::Done);
    let shown = wiki.ben().props(&format!("/pages/{page}"));
    assert_eq!(shown["page"]["role"], "edit");
}

#[test]
fn a_restricted_page_opens_while_sharing_to_nobody_but_the_chosen() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let top = wiki.page(space, None, "Wages", "x");
    let page = wiki.page(space, Some(top), "Bonus", "x");
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.put(&format!("/pages/{top}/restrictions"), only);
    let seen = wiki.data(&format!("/pages/{page}/share/3"));
    assert_eq!(
        (&seen["space"], &seen["pages"]),
        (&Value::Null, &json!(["Wages"]))
    );
    let door = format!("/pages/{page}/share/3");
    assert_eq!(wiki.ben().get(&door), Answer::NotFound);
    assert_eq!(let_in(wiki.ada(), page, "3", "view"), Answer::Done);
    assert!(!wiki.cleo().is_closed(page));
    assert!(wiki.ben().is_closed(page));
}

#[test]
fn whoever_mentions_somebody_without_access_learns_it() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(space, None, "Tide table", "x");
    let path = format!("/pages/{page}/unseen");
    assert_eq!(wiki.ada().data(&path), json!([]));
    wiki.publish(page, "Tide table", mention(3));
    let cleo = json!([{"id": "3", "name": "Cleo Diaz"}]);
    assert_eq!(wiki.data(&path), cleo);
    assert_eq!(wiki.ben().data(&path), json!([]));
    assert_eq!(wiki.cleo().get(&path), Answer::NotFound);
    let comments = format!("/pages/{page}/comments");
    wiki.ben().post(&comments, json!({"body": mention(3)}));
    assert_eq!(wiki.data(&path), cleo);
    assert_eq!(let_in(wiki.ada(), page, "3", "view"), Answer::Done);
    assert_eq!(wiki.data(&path), json!([]));
    assert_eq!(wiki.ben().data(&path), json!([]));
}

fn with_groups(wiki: &mut Wiki, page: i64, groups: &[&str], role: Option<&str>) -> Answer {
    let input = json!({"people": [], "groups": groups, "words": "", "role": role});
    let answer = wiki.post(&format!("/pages/{page}/share"), input);
    wiki.app.run_jobs().unwrap();
    answer
}

fn told(wiki: &mut Wiki) -> Vec<Value> {
    words_sent(wiki)
        .iter()
        .map(|sent| sent[1].clone())
        .collect()
}

#[test]
fn a_group_is_told_also_by_who_is_not_in_it_and_who_left_is_not() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let page = wiki.page(space, None, "Tide table", "x");
    wiki.app.stand_ins().set_members("20", &["2", "3"]);
    words_sent(&mut wiki);
    let both = json!({"people": ["2"], "groups": ["20"], "words": "Look"});
    let path = format!("/pages/{page}/share");
    assert_eq!(wiki.post(&path, both), Answer::Done);
    assert_eq!(told(&mut wiki), [json!(["2"])]);
    wiki.app.run_jobs().unwrap();
    let sent = words_sent(&mut wiki);
    assert_eq!((&sent[0][0], &sent[0][1]), (&json!("note"), &json!(["3"])));
    wiki.app.stand_ins().set_members("20", &["1", "2"]);
    assert_eq!(with_groups(&mut wiki, page, &["20"], None), Answer::Done);
    assert_eq!(told(&mut wiki), [json!(["2"])]);
    let unknown = with_groups(&mut wiki, page, &["99"], None);
    assert_eq!(unknown, Answer::NotFound);
    assert!(is_refused(&with_groups(&mut wiki, page, &[], None)));
    assert!(told(&mut wiki).is_empty());
}

#[test]
fn a_group_is_let_in_as_a_group_and_only_by_who_may() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(space, None, "Wages", "x");
    wiki.app.stand_ins().set_members("20", &["2", "3"]);
    let only = json!({"view": [{"kind": "user", "id": "2"}], "edit": []});
    wiki.put(&format!("/pages/{page}/restrictions"), only);
    let door = format!("/pages/{page}/share/groups/20");
    let seen = wiki.data(&door);
    let expected = json!({"is_open": false, "may_open": true, "is_closed_above": false, "space": "Space team", "pages": ["Wages"]});
    assert_eq!(seen, expected);
    assert_eq!(wiki.cleo().get(&door), Answer::NotFound);
    words_sent(&mut wiki);
    let closed = with_groups(wiki.ada(), page, &["20"], None);
    assert_eq!(closed, Answer::Done);
    assert_eq!(told(&mut wiki), [json!(["2"])]);
    let role = Some("admin");
    assert_eq!(with_groups(&mut wiki, page, &["20"], role), Answer::Done);
    assert!(wiki.cleo().is_closed(page));
    let role = Some("view");
    words_sent(&mut wiki);
    let answer = with_groups(wiki.ada(), page, &["20"], role);
    assert_eq!(answer, Answer::Done);
    assert_eq!(told(&mut wiki), [json!(["2", "3"])]);
    assert!(!wiki.cleo().is_closed(page));
    assert_eq!(wiki.ada().data(&door)["is_open"], true);
    wiki.app.stand_ins().set_members("20", &["2"]);
    assert!(wiki.cleo().is_closed(page));
}
