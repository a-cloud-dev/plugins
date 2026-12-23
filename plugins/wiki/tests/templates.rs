use acloud::pages::Answer;
use acloud::serde_json::{from_str, json};

use crate::kit::{Wiki, text};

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
    let Answer::Data(started) = wiki.post(&format!("/pages/{new}/start"), input) else {
        panic!("the template was not used");
    };
    let started: acloud::serde_json::Value = from_str(&started).expect("JSON");
    assert_eq!(started["title"], "Visit Quay Ltd");
    assert_eq!(started["doc"], text("Meet Quay Ltd on {{Day}}"));
    let path = format!("/pages/{new}");
    wiki.publish(new, "Visit", text("x"));
    let labels = wiki.props(&path)["labels"].clone();
    assert_eq!(labels, json!(["own", "sales", "visit"]));
}
