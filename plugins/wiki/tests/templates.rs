use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Wiki, is_refused, text};

#[test]
fn a_template_brings_its_labels_and_asks_for_its_gaps() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(
        space,
        None,
        "Visit {{Customer}}",
        "Meet {{Customer}} on {{Day}}",
    );
    let labels = json!({"labels": ["sales", "visit"]});
    wiki.put(&format!("/pages/{page}/labels"), labels);
    let named = json!({"title": "Visit {{Customer}}"});
    let saved = wiki.post(&format!("/pages/{page}/template"), named);
    assert_eq!(saved, Answer::Done);
    let list = wiki.data("/spaces/TEAM/templates");
    let id = list[24]["id"].as_str().expect("an id").to_owned();
    let shown = wiki.data(&format!("/spaces/TEAM/templates/{id}"));
    assert_eq!(
        shown["gaps"],
        json!([{"name": "Customer", "choices": []}, {"name": "Day", "choices": []}])
    );
    assert_eq!(shown["labels"], json!(["sales", "visit"]));

    let new = wiki.draft(space, None, "");
    wiki.put(&format!("/pages/{new}/labels"), json!({"labels": ["own"]}));
    let input = json!({"template": id, "values": {"Customer": "Quay Ltd", "Day": ""}});
    let path = format!("/pages/{new}");
    let room = wiki.props(&format!("{path}/edit"))["room"].clone();
    let opened = Answer::Redirect(format!("{path}/edit"));
    assert_eq!(wiki.post(&format!("{path}/start"), input.clone()), opened);
    assert!(is_refused(&wiki.post(&format!("{path}/start"), input)));
    let edit = wiki.props(&format!("{path}/edit"));
    assert_ne!(edit["room"], room);
    let started = &edit["draft"];
    assert_eq!(started["title"], "Visit Quay Ltd");
    assert_eq!(started["doc"], text("Meet Quay Ltd on {{Day}}"));
    wiki.publish(new, "Visit", text("x"));
    let labels = wiki.props(&path)["labels"].clone();
    assert_eq!(labels, json!(["own", "sales", "visit"]));
}

#[test]
fn a_template_for_all_spaces_is_in_the_hands_of_who_runs_its_space() {
    let mut wiki = Wiki::start();
    let team = wiki.space("team", json!({}));
    wiki.space("crew", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(team, None, "Round", "Look at the winch");
    wiki.post(
        &format!("/pages/{page}/template"),
        json!({"title": "Round"}),
    );
    let list = wiki.data("/spaces/TEAM/templates");
    let number = list[24]["custom"].as_i64().expect("a number");
    let path = format!("/spaces/TEAM/templates/{number}");
    let other = format!("/spaces/BEN/templates/custom:{number}");

    let refused = |answer: &Answer| !matches!(answer, Answer::Done | Answer::Redirect(_));
    wiki.ben().space("ben", json!({}));
    assert_eq!(
        wiki.data("/spaces/BEN/templates").as_array().unwrap().len(),
        24
    );
    assert!(!matches!(wiki.get(&other), Answer::Data(_)));
    assert!(refused(
        &wiki.put(&format!("{path}/shared"), json!({"on": true}))
    ));
    assert_eq!(
        wiki.ada()
            .put(&format!("{path}/shared"), json!({"on": true})),
        Answer::Done
    );

    let offered = wiki.ben().data("/spaces/BEN/templates");
    assert_eq!(offered[24]["group"], "all");
    assert_eq!(offered[24]["title"], "Round");
    assert_eq!(wiki.data(&other)["doc"], text("Look at the winch"));
    assert!(refused(&wiki.delete(&path)));
    assert!(refused(
        &wiki.delete(&format!("/spaces/BEN/templates/{number}"))
    ));
    let input = json!({"title": "Mine", "emoji": "", "doc": text("x"), "force": true});
    assert!(refused(&wiki.put(&path, input)));
    let home = wiki.home("BEN");
    let space = wiki.props("/spaces/BEN/pages")["frame"]["space"]["id"]
        .as_i64()
        .unwrap();
    let new = wiki.draft(space, Some(home), "");
    let start = json!({"template": format!("custom:{number}"), "values": {}});
    wiki.post(&format!("/pages/{new}/start"), start);
    let draft = wiki.props(&format!("/pages/{new}/edit"))["draft"].clone();
    assert_eq!(draft["doc"], text("Look at the winch"));

    wiki.ada()
        .put(&format!("{path}/shared"), json!({"on": false}));
    assert!(!matches!(wiki.ben().get(&other), Answer::Data(_)));
}
