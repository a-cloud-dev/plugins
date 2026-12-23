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
