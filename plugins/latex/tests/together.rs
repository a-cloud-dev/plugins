use acloud::pages::Answer;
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

#[test]
fn a_text_taken_again_is_handed_to_the_room_and_not_written_beside_it() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let sources = desk.entry(project, "sources.bib");
    let file = {
        let mut held = desk.app.stand_ins();
        let file = held.add_file(None, "sources.bib", b"@book{new}\r\n");
        held.give_file("1", &file, false);
        file
    };
    let path = format!("/projects/{project}");
    let before = desk.data(&format!("{path}/entries/{sources}"));
    let input = json!({"file": file, "folder": ""});
    let answer = desk.post(&format!("{path}/from-files"), input);
    let expected = json!([{"id": sources, "body": "@book{new}\n"}]);
    assert_eq!(Desk::answered(&answer), expected);
    assert_eq!(desk.data(&format!("{path}/entries/{sources}")), before);
    let answer = desk.send(&format!("{path}/files"), json!({}), "sources.bib", b"@a{b}");
    assert_eq!(Desk::answered(&answer)[0]["body"], "@a{b}");
}

#[test]
fn a_text_that_becomes_another_kind_of_file_is_a_new_one() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let sources = desk.entry(project, "sources.bib");
    let path = format!("/projects/{project}");
    desk.typed(project, "1", json!({sources.to_string(): "Last words"}));
    let answer = desk.send(
        &format!("{path}/files"),
        json!({}),
        "sources.bib",
        b"\0\x01",
    );
    assert_eq!(Desk::answered(&answer), json!([]));
    assert_ne!(desk.entry(project, "sources.bib"), sources);
    let past = desk.data(&format!("{path}/versions"));
    let version = past["versions"][0]["id"].clone();
    let text = desk.data(&format!("{path}/versions/{version}/text?path=sources.bib"));
    assert_eq!(text, "Last words");
}

#[test]
fn a_file_is_deleted_with_its_last_words_in_a_version() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let sources = desk.entry(project, "sources.bib");
    let path = format!("/projects/{project}");
    desk.waiting(
        project,
        "1",
        json!({"files": {sources.to_string(): "Last words"}}),
    );
    desk.delete(&format!("{path}/entries/{sources}"));
    let past = desk.data(&format!("{path}/versions"));
    let version = past["versions"][0]["id"].clone();
    let text = desk.data(&format!("{path}/versions/{version}/text?path=sources.bib"));
    assert_eq!(text, "Last words");
}

#[test]
fn a_text_that_is_too_long_is_not_called_saved() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let main = desk.entry(project, "main.tex").to_string();
    let sources = desk.entry(project, "sources.bib");
    let path = format!("/projects/{project}");
    let long = "word ".repeat(450_000);
    let state = json!({"files": {main: long, sources.to_string(): "@a{b}"}});
    desk.waiting(project, "1", state);
    for _ in 0..2 {
        let answer = desk.post(&format!("{path}/save"), json!({"wrote": true}));
        assert_eq!(Desk::answered(&answer)["is_too_long"], true);
    }
    assert_eq!(desk.data(&format!("{path}/entries/{sources}")), "@a{b}");
    let answer = desk.post(&format!("{path}/keep"), json!({}));
    assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
}

#[test]
fn a_picture_nobody_needs_is_let_go() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    desk.send(
        &format!("{path}/files"),
        json!({}),
        "quay.png",
        b"\x89PNG\0",
    );
    let blob = desk.props(&path)["entries"][1]["blob"].clone();
    let blob = blob.as_str().expect("a blob").to_owned();
    let copy = Desk::made(&desk.post(&format!("{path}/copy"), json!({})));
    let is_kept = |desk: &mut Desk, project: i64| {
        let at = format!("/projects/{project}");
        desk.put(&format!("{at}/trashed"), json!({"on": true}));
        desk.delete(&at);
        desk.app.run_jobs().expect("the jobs run");
        desk.app
            .stand_ins()
            .blob(&blob)
            .is_some_and(|(_, kept)| kept)
    };
    assert!(is_kept(&mut desk, project));
    assert!(!is_kept(&mut desk, copy));
}
