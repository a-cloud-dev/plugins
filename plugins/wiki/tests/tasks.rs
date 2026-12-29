use crate::kit::{Wiki, is_refused, text};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

fn item(mark: &str, person: Option<i64>, words: &str, due: &str) -> Value {
    let mut inside = Vec::new();
    if let Some(person) = person {
        inside.push(json!({"type": "mention", "attrs": {"userId": person, "label": "@someone"}}));
    }
    inside.push(json!({"type": "text", "text": format!(" {words}")}));
    if !due.is_empty() {
        inside.push(json!({"type": "due", "attrs": {"date": due}}));
    }
    json!({"type": "paragraph", "attrs": {"list": {"kind": "bullet", "level": 0, "text": mark}}, "content": inside})
}

fn doc(items: &[Value]) -> Value {
    json!({"type": "doc", "content": items})
}

fn names(shown: &Value) -> Vec<&str> {
    let tasks = shown["tasks"].as_array().expect("a list");
    tasks
        .iter()
        .map(|one| one["text"].as_str().expect("a text"))
        .collect()
}

#[test]
fn a_task_belongs_to_the_person_in_its_line_and_the_earliest_day_comes_first() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let page = wiki.page(space, None, "Plan", "x");
    let tasks = [
        item("☐", Some(2), "check the crane", ""),
        item("☐", None, "buy rope", ""),
        item("☐", Some(2), "call the pilot", "2027-01-05"),
        item("☑", Some(2), "paint the boat", ""),
    ];
    wiki.publish(page, "Plan", doc(&tasks));
    let mine = wiki.ben().props("/tasks");
    assert_eq!(names(&mine), ["call the pilot", "check the crane"]);
    assert_eq!(names(&wiki.props("/")), names(&mine));
    assert_eq!(names(&wiki.props("/tasks?done=yes")), ["paint the boat"]);
    assert_eq!(names(&wiki.ada().props("/tasks?who=all")).len(), 3);
    assert_eq!(names(&wiki.props("/tasks?who=2&space=TEAM")).len(), 2);
    assert!(names(&wiki.props("/tasks")).is_empty());
    let first = &mine["tasks"][0];
    let tick = json!({"version": first["version"], "item": first["item"], "done": true});
    let path = format!("/pages/{page}/tick");
    assert_eq!(wiki.ben().put(&path, tick), Answer::Done);
    assert_eq!(names(&wiki.props("/tasks")), ["check the crane"]);
    wiki.ada().publish(page, "Plan", text("nothing left"));
    assert!(names(&wiki.ben().props("/tasks")).is_empty());
}

#[test]
fn tasks_on_pages_one_may_not_see_stay_hidden() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "view");
    let page = wiki.page(space, None, "Plan", "x");
    wiki.publish(page, "Plan", doc(&[item("☐", Some(2), "secret", "")]));
    let shown = wiki.ben().props("/tasks");
    assert_eq!(names(&shown), ["secret"]);
    assert_eq!(shown["tasks"][0]["editable"], false);
    let only = json!({"view": [{"kind": "user", "id": "1"}], "edit": []});
    let path = format!("/pages/{page}/restrictions");
    assert_eq!(wiki.ada().put(&path, only), Answer::Done);
    let hidden = wiki.ben().props("/tasks?who=all");
    assert!(names(&hidden).is_empty());
    assert_eq!(hidden["people"], json!([]));
    let trash = json!({"state": "trashed"});
    wiki.ada().put(&format!("/pages/{page}/state"), trash);
    assert!(names(&wiki.props("/tasks?who=all")).is_empty());
}

#[test]
fn a_status_is_set_by_those_who_may_edit_and_offered_again_in_the_space() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "comment");
    let page = wiki.page(space, None, "Plan", "x");
    let path = format!("/pages/{page}/status");
    let own = json!({"text": "With the captain", "colour": "violet"});
    assert_eq!(wiki.put(&path, own.clone()), Answer::Done);
    assert_eq!(wiki.props(&format!("/pages/{page}"))["page"]["status"], own);
    assert_eq!(wiki.data("/spaces/TEAM/statuses"), json!([own]));
    let loud = json!({"text": "x".repeat(25), "colour": "red"});
    assert!(is_refused(&wiki.put(&path, loud)));
    let none = json!({"text": "", "colour": ""});
    assert_eq!(wiki.ben().put(&path, none.clone()), Answer::Denied);
    assert_eq!(wiki.ada().put(&path, none), Answer::Done);
    let shown = wiki.props(&format!("/pages/{page}"));
    assert_eq!(shown["page"]["status"], Value::Null);
}

#[test]
fn tasks_are_narrowed_by_day_label_and_author() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    wiki.grant("TEAM", "user", "2", "edit");
    let days = ["2027-01-04", "2027-01-05", "2027-01-11", "2027-01-12", ""];
    let tasks: Vec<Value> = days
        .iter()
        .map(|day| item("☐", None, &format!("by {day}"), day))
        .collect();
    let page = wiki.page(space, None, "Plan", "x");
    wiki.publish(page, "Plan", doc(&tasks));
    let labels = json!({"labels": ["winter"]});
    wiki.put(&format!("/pages/{page}/labels"), labels);
    let other = wiki.ben().page(space, None, "Other", "x");
    wiki.publish(other, "Other", doc(&[item("☐", None, "of Ben", "")]));
    let mut seen = |query: &str| {
        let path = format!("/tasks?who=all&day=2027-01-05&{query}");
        let shown = wiki.props(&path);
        names(&shown).join(", ")
    };
    assert_eq!(seen("due=late"), "by 2027-01-04");
    assert_eq!(seen("due=today"), "by 2027-01-05");
    assert_eq!(seen("due=week"), "by 2027-01-05, by 2027-01-11");
    assert_eq!(seen("due=none&author=1"), "by");
    assert_eq!(seen("author=2"), "of Ben");
    assert_eq!(seen("label=winter&due=none"), "by");
    assert_eq!(seen("label=summer"), "");
    let shown = wiki.props("/tasks");
    assert_eq!(shown["labels"], json!(["winter"]));
    let authors = shown["authors"].as_array().expect("a list");
    assert_eq!(authors.len(), 2);
}

#[test]
fn a_long_list_of_tasks_can_be_shown_to_its_end() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Plan", "x");
    let lines: Vec<Value> = (0..230)
        .map(|number| item("☐", None, &format!("rope {number}"), ""))
        .collect();
    wiki.publish(page, "Plan", doc(&lines));
    let first = wiki.props("/tasks?who=all");
    assert_eq!(names(&first).len(), 100);
    assert_eq!(
        first["part"],
        json!({"page": 0, "from": 1, "to": 100, "total": 230})
    );
    let last = wiki.props("/tasks?who=all&page=2");
    assert_eq!((names(&last).len(), &last["part"]["to"]), (30, &json!(230)));
    for odd in ["-4", "9", "x"] {
        let shown = wiki.props(&format!("/tasks?who=all&page={odd}"));
        assert_eq!(
            (names(&shown).len(), &shown["part"]["page"]),
            (100, &json!(0))
        );
    }
}
