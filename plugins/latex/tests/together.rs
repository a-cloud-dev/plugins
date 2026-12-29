use acloud::serde_json::json;

use crate::kit::Desk;

#[test]
fn what_the_room_holds_is_saved_once() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex");
    desk.typed(project, "1", json!({main.to_string(): "New text"}));
    let again = desk.post(
        &format!("/projects/{project}/copy"),
        json!({"title": "Copy"}),
    );
    let copy = Desk::made(&again);
    let main = desk.entry(copy, "main.tex");
    assert_eq!(desk.state(copy)["files"][main.to_string()], "New text");
}

#[test]
fn a_file_of_another_project_is_not_written() {
    let mut desk = Desk::start();
    let one = desk.project("blank");
    let other = desk.project("blank");
    let foreign = desk.entry(other, "main.tex");
    desk.typed(one, "1", json!({foreign.to_string(): "Taken over"}));
    let copy = Desk::made(&desk.post(&format!("/projects/{other}/copy"), json!({})));
    let main = desk.entry(copy, "main.tex");
    assert_ne!(desk.state(copy)["files"][main.to_string()], "Taken over");
}
