use crate::kit::{Wiki, is_refused, titles};
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};

fn listed(wiki: &mut Wiki, query: &str) -> Vec<String> {
    titles(&wiki.props(&format!("/spaces/TEAM/pages{query}"))["rows"])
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
    let there = wiki.props("/spaces/CREW/pages")["rows"].clone();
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
        wiki.props("/spaces/TEAM/pages")["rows"][2]["above"],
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

fn change(wiki: &mut Wiki, input: Value) -> Value {
    match wiki.post("/several", input) {
        Answer::Data(back) => from_str(&back).expect("data is JSON"),
        other => panic!("{other:?}"),
    }
}

fn below(wiki: &mut Wiki, of: Option<i64>) -> Vec<String> {
    let tree = wiki.props("/spaces/TEAM/pages")["frame"]["tree"].clone();
    let nodes = tree.as_array().cloned().unwrap_or_default();
    let found = nodes.iter().filter(|node| node["parent"] == json!(of));
    titles(&found.cloned().collect())
}

#[test]
fn moved_pages_go_back_to_the_place_each_of_them_had() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let quay = wiki.page(space, None, "Quay", "x");
    let crane = wiki.page(space, None, "Crane", "x");
    let radio = wiki.page(space, None, "Radio", "x");
    wiki.page(space, None, "Rules", "x");
    let before = below(&mut wiki, None);
    let move_in =
        json!({"pages": [crane, radio], "action": "move", "space": space, "parent": quay});
    let back = change(&mut wiki, move_in.clone());
    assert!(!below(&mut wiki, None).contains(&"Crane".to_owned()));
    assert_eq!(wiki.post("/several/back", back), Answer::Done);
    assert_eq!(below(&mut wiki, None), before);
    let back = change(&mut wiki, move_in);
    wiki.post(&format!("/pages/{radio}/move"), json!({"space": space}));
    assert!(is_refused(&wiki.post("/several/back", back)));
    assert!(!below(&mut wiki, None).contains(&"Crane".to_owned()));
}

#[test]
fn removed_pages_come_back_unless_somebody_decided_anew() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let quay = wiki.page(space, None, "Quay", "x");
    let berth = wiki.page(space, Some(quay), "Berth", "x");
    let radio = wiki.page(space, None, "Radio", "x");
    for action in ["archived", "trashed"] {
        let input = json!({"pages": [quay, berth, radio], "action": action});
        let back = change(&mut wiki, input);
        assert!(listed(&mut wiki, "").is_empty());
        assert_eq!(wiki.post("/several/back", back), Answer::Done);
        assert_eq!(listed(&mut wiki, ""), ["Berth", "Quay", "Radio"]);
    }
    let input = json!({"pages": [quay, radio], "action": "archived"});
    let back = change(&mut wiki, input);
    let state = format!("/pages/{radio}/state");
    wiki.put(&state, json!({"state": "current"}));
    wiki.put(&state, json!({"state": "archived"}));
    assert!(is_refused(&wiki.post("/several/back", back)));
    assert!(listed(&mut wiki, "").is_empty());
}

#[test]
fn labels_go_back_without_touching_what_others_added() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let quay = wiki.page(space, None, "Quay", "x");
    let radio = wiki.page(space, None, "Radio", "x");
    let put = |labels: &[&str]| json!({"labels": labels});
    wiki.put(&format!("/pages/{quay}/labels"), put(&["port"]));
    let input = json!({"pages": [quay, radio], "action": "label", "labels": ["Port", "safe"]});
    let back = change(&mut wiki, input);
    wiki.put(
        &format!("/pages/{radio}/labels"),
        put(&["port", "safe", "new"]),
    );
    assert_eq!(wiki.post("/several/back", back), Answer::Done);
    assert_eq!(labels(&mut wiki, quay), json!(["port"]));
    assert_eq!(labels(&mut wiki, radio), json!(["new"]));
    let input = json!({"pages": [quay, radio], "action": "unlabel", "labels": ["port"]});
    let back = change(&mut wiki, input);
    wiki.post("/several/back", back);
    assert_eq!(labels(&mut wiki, quay), json!(["port"]));
    assert_eq!(labels(&mut wiki, radio), json!(["new"]));
}

#[test]
fn whoever_only_reads_sees_all_pages_and_changes_none() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({"default_role": "view"}));
    let quay = wiki.page(space, None, "Quay", "x");
    let radio = wiki.page(space, None, "Radio", "x");
    let input = json!({"pages": [quay, radio], "action": "archived"});
    let back = change(&mut wiki, input);
    assert_eq!(
        wiki.ben().post("/several/back", back.clone()),
        Answer::Denied
    );
    wiki.ada().post("/several/back", back);
    wiki.ben();
    assert_eq!(listed(&mut wiki, "?count=1"), ["Quay", "Radio"]);
    let input = json!({"pages": [quay], "action": "archived"});
    assert_eq!(wiki.post("/several", input), Answer::Denied);
}

fn cost(wiki: &mut Wiki, path: &str) -> u32 {
    wiki.props(path);
    wiki.app.platform_calls()
}

#[test]
fn the_list_costs_the_same_however_many_pages_it_shows() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let quay = wiki.page(space, None, "Quay", "x");
    let few = cost(&mut wiki, "/spaces/TEAM/pages");
    assert!(few > 0);
    for at in 0..30 {
        let above = (at % 2 == 0).then_some(quay);
        let page = wiki.page(space, above, &format!("Page {at}"), "x");
        let labels = json!({"labels": [format!("label{at}")]});
        wiki.put(&format!("/pages/{page}/labels"), labels);
    }
    assert_eq!(listed(&mut wiki, "").len(), 31);
    assert_eq!(cost(&mut wiki, "/spaces/TEAM/pages"), few);
}
