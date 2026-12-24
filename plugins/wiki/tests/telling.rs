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
