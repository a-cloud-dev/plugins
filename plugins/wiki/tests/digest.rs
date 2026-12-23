use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::Wiki;

fn told(wiki: &mut Wiki) -> Vec<(Vec<String>, String)> {
    wiki.app.stand_ins().notifications.clear();
    wiki.app
        .run_job("daily_digest", "null")
        .expect("the job runs");
    let mut held = wiki.app.stand_ins();
    let sent = held.notifications.drain(..);
    sent.map(|(people, note)| (people, note.arguments[0].1.clone()))
        .collect()
}

#[test]
fn whoever_wants_it_hears_once_a_day_what_others_changed() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let on = json!({"on": true});
    for title in ["One", "Two", "Three", "Four"] {
        wiki.page(space, None, title, "x");
    }
    assert!(told(&mut wiki).is_empty());
    assert_eq!(wiki.ada().put("/daily", on.clone()), Answer::Done);
    assert_eq!(wiki.ben().put("/daily", on), Answer::Done);
    assert_eq!(wiki.ben().props("/")["daily"], true);
    let ben = (vec!["2".to_owned()], "Four, Three, Two +2".to_owned());
    assert_eq!(told(&mut wiki), [ben]);
    assert_eq!(wiki.ben().put("/daily", json!({"on": false})), Answer::Done);
    assert!(told(&mut wiki).is_empty());
}

#[test]
fn the_summary_names_nothing_from_closed_spaces_and_restricted_pages() {
    let mut wiki = Wiki::start();
    let open = wiki.space("team", json!({"default_role": "view"}));
    let closed = wiki.space("board", json!({}));
    wiki.grant("BOARD", "user", "2", "view");
    let secret = wiki.page(open, None, "Secret", "x");
    wiki.page(closed, None, "Budget", "x");
    let only_ada = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    let answer = wiki.put(&format!("/pages/{secret}/restrictions"), only_ada);
    assert_eq!(answer, Answer::Done);
    wiki.ben().put("/daily", json!({"on": true}));
    let (_, titles) = told(&mut wiki).remove(0);
    assert!(titles.contains("Budget") && !titles.contains("Secret"));
    wiki.ada().grant("BOARD", "user", "2", "none");
    let (_, titles) = told(&mut wiki).remove(0);
    assert_eq!(titles, "Home");
}
