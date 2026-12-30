use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Kit, reason};

#[test]
fn a_move_is_taken_back_and_brought_again() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let left = kit.person("Jonas Barkholt", "Production", Some(top));
    let right = kit.person("Elif Yildirim", "Sales", Some(top));
    let step = kit.changed(left, json!({"lead": right}));
    assert_eq!(kit.undo(&step), Answer::Done);
    assert_eq!(kit.named("Jonas Barkholt").lead, Some(top));
    assert_eq!(kit.undo(&step), Answer::NotFound);
    let path = kit.at("/changes");
    let steps = kit.props(&path)["steps"]["steps"].clone();
    assert_eq!(steps[0]["action"], "undone");
    let again = steps[0]["step"].as_str().expect("a step").to_owned();
    assert_eq!(kit.undo(&again), Answer::Done);
    assert_eq!(kit.named("Jonas Barkholt").lead, Some(right));
}

#[test]
fn what_changed_again_is_not_overwritten() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    let step = kit.changed(seat, json!({"title": "Boss"}));
    kit.changed(seat, json!({"title": "Chair"}));
    let why = reason(kit.undo(&step));
    assert!(why.contains("changed again"), "{why}");
    assert_eq!(kit.named("Mara Lindqvist").title, "Chair");
}

#[test]
fn the_history_says_who_changed_what() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let seat = kit.person("Jonas Barkholt", "Production", None);
    kit.let_in("user:2", Some("edit"));
    kit.ben()
        .changed(seat, json!({"lead": top, "title": "Head"}));
    let path = kit.at("/changes");
    let steps = kit.props(&path)["steps"]["steps"].clone();
    let newest = &steps[0];
    assert_eq!(
        (&newest["by"], &newest["action"]),
        (&json!("Ben Cole"), &json!("moved"))
    );
    assert_eq!(
        newest["lines"][0]["differences"],
        json!([
            {"field": "title", "before": "Production", "after": "Head"},
            {"field": "lead", "before": "", "after": "Mara Lindqvist"}
        ])
    );
    assert_eq!(steps.as_array().map(Vec::len), Some(3));
    assert_eq!(steps[2]["lines"][0]["kind"], "added");
}

#[test]
fn a_lead_takes_back_only_their_own_part() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let ben = kit.account("2", "Mechanics", Some(top));
    let under = kit.person("Omar Haddad", "Engineer", Some(ben));
    let other = kit.changed(top, json!({"title": "Chair"}));
    kit.settle(true, true, &[]);
    let own = kit.ben().changed(under, json!({"title": "Senior"}));
    assert_eq!(kit.undo(&own), Answer::Done);
    assert!(matches!(kit.undo(&other), Answer::Invalid(_)));
}
