use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::Desk;

fn only(desk: &mut Desk) -> Value {
    desk.props("/")["projects"][0].clone()
}

#[test]
fn tags_and_the_archive_are_ones_own() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    desk.shared(project, "2", "view");
    desk.ben();
    let tags = json!({"tags": [" Thesis ", "thesis", "", "Two  words"]});
    assert_eq!(desk.put(&format!("{path}/tags"), tags), Answer::Done);
    desk.put(&format!("{path}/archived"), json!({"on": true}));
    desk.put(&format!("{path}/starred"), json!({"on": true}));
    let of_ben = only(&mut desk);
    assert_eq!(of_ben["tags"], json!(["Thesis", "Two words"]));
    assert_eq!(
        (&of_ben["archived"], &of_ben["starred"]),
        (&json!(true), &json!(true))
    );
    let of_ada = only(desk.ada());
    assert_eq!(
        (&of_ada["tags"], &of_ada["archived"]),
        (&json!([]), &json!(false))
    );
    let many: Vec<String> = (0..21).map(|at| format!("tag {at}")).collect();
    let refused = desk.put(&format!("{path}/tags"), json!({"tags": many}));
    assert!(matches!(refused, Answer::Invalid(_)), "{refused:?}");
}

#[test]
fn a_project_goes_to_somebody_who_writes_in_it() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    let to_ben = json!({"id": "user:2"});
    desk.shared(project, "2", "comment");
    let refused = desk.put(&format!("{path}/owner"), to_ben.clone());
    assert!(matches!(refused, Answer::Invalid(_)), "{refused:?}");
    desk.shared(project, "2", "edit");
    assert_eq!(desk.put(&format!("{path}/owner"), to_ben), Answer::Done);
    let of_ada = only(&mut desk);
    assert_eq!(
        (&of_ada["role"], &of_ada["is_mine"]),
        (&json!("edit"), &json!(false))
    );
    let of_ben = only(desk.ben());
    assert_eq!(
        (&of_ben["role"], &of_ben["is_mine"]),
        (&json!("owner"), &json!(true))
    );
    let back = desk.put(&format!("{path}/owner"), json!({"id": "user:1"}));
    assert_eq!(back, Answer::Done);
    assert_eq!(only(desk.ada())["role"], "owner");
}

#[test]
fn a_project_serves_as_a_template_for_everybody_who_can_open_it() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let path = format!("/projects/{project}");
    desk.shared(project, "2", "view");
    let on = json!({"on": true});
    let refused = desk.ben().put(&format!("{path}/template"), on.clone());
    assert_ne!(refused, Answer::Done);
    assert_eq!(only(&mut desk)["is_template"], json!(false));
    let done = desk.ada().put(&format!("{path}/template"), on);
    assert_eq!(done, Answer::Done);
    assert_eq!(only(desk.ben())["is_template"], json!(true));
    let made = desk.post(&format!("{path}/copy"), json!({}));
    let copy = Desk::made(&made);
    let rows = desk.props("/")["projects"].clone();
    let one = rows.as_array().and_then(|rows| {
        let is_it = |row: &&Value| row["id"] == json!(copy);
        rows.iter().find(is_it).cloned()
    });
    assert_eq!(
        one.map(|row| row["is_template"].clone()),
        Some(json!(false))
    );
}
