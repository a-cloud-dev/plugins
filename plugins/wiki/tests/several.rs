use crate::kit::{Wiki, is_refused, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn listed(wiki: &mut Wiki, query: &str) -> Vec<String> {
    titles(&wiki.props(&format!("/spaces/TEAM/several{query}"))["rows"])
}

fn labels(wiki: &mut Wiki, page: i64) -> Value {
    wiki.props(&format!("/pages/{page}"))["labels"].clone()
}

#[test]
fn several_pages_are_labelled_moved_and_removed_in_one_step() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let away = wiki.space("crew", json!({}));
    let quay = wiki.page(space, None, "Quay", "x");
    let crane = wiki.page(space, Some(quay), "Crane", "x");
    let radio = wiki.page(space, None, "Radio", "x");
    let rules = wiki.page(space, None, "Rules", "x");
    let all = ["Crane", "Quay", "Radio", "Rules"];
    assert_eq!(listed(&mut wiki, ""), all);
    assert_eq!(
        listed(&mut wiki, "?q=R&sort=old"),
        ["Crane", "Radio", "Rules"]
    );
    let label = json!({"pages": [crane, radio], "action": "label", "labels": ["Port", "#Safe"]});
    wiki.post("/several", label);
    assert_eq!(labels(&mut wiki, crane), json!(["port", "safe"]));
    let unlabel = json!({"pages": [crane, rules], "action": "unlabel", "labels": ["PORT"]});
    wiki.post("/several", unlabel);
    assert_eq!(labels(&mut wiki, crane), json!(["safe"]));
    assert_eq!(labels(&mut wiki, radio), json!(["port", "safe"]));
    let moved = json!({"pages": [quay, crane, radio], "action": "move", "space": away});
    wiki.post("/several", moved);
    assert_eq!(listed(&mut wiki, ""), ["Rules"]);
    let there = wiki.props("/spaces/CREW/several")["rows"].clone();
    assert_eq!(titles(&there), ["Crane", "Quay", "Radio"]);
    assert_eq!(there[0]["above"], "Quay");
    wiki.post(
        "/several",
        json!({"pages": [crane, quay], "action": "trashed"}),
    );
    let trash = wiki.props("/spaces/CREW/trash")["trashed"].clone();
    assert_eq!(
        (titles(&trash), &trash[0]["below"]),
        (vec!["Quay".to_owned()], &json!(1))
    );
}

#[test]
fn one_page_that_cannot_be_changed_stops_all_and_is_named() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "edit"}));
    let radio = wiki.page(space, None, "Radio", "x");
    let quay = wiki.page(space, None, "Quay", "x");
    let berth = wiki.page(space, Some(quay), "Berth", "x");
    let under = json!({"pages": [radio, quay], "action": "move", "space": space, "parent": berth});
    let answer = wiki.post("/several", under);
    assert!(is_refused(&answer) && format!("{answer:?}").contains("Quay: "));
    assert_eq!(
        wiki.props("/spaces/TEAM/several")["rows"][2]["above"],
        json!(null)
    );
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    wiki.put(&format!("/pages/{quay}/restrictions"), only);
    wiki.ben();
    assert_eq!(listed(&mut wiki, ""), ["Radio"]);
    let taken = json!({"pages": [radio, quay], "action": "trashed"});
    assert!(matches!(wiki.post("/several", taken), Answer::NotFound));
    assert_eq!(listed(&mut wiki, ""), ["Radio"]);
    let none = json!({"pages": [], "action": "trashed"});
    assert!(is_refused(&wiki.post("/several", none)));
    let cleo = json!({"pages": [radio], "action": "label", "labels": ["x"]});
    wiki.ada().grant("TEAM", "everyone", "", "view");
    let answer = wiki.cleo().post("/several", cleo);
    assert!(matches!(answer, Answer::Denied), "{answer:?}");
}
