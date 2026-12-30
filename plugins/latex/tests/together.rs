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
    let before = desk.whole(&format!("{path}/entries/{sources}?part={{part}}"));
    let input = json!({"file": file, "folder": ""});
    let answer = desk.post(&format!("{path}/from-files"), input);
    let fresh = Desk::answered(&answer);
    assert_eq!(fresh[0]["id"], sources);
    assert_eq!(desk.content(project, &fresh[0]["content"]), "@book{new}\n");
    assert_eq!(
        desk.whole(&format!("{path}/entries/{sources}?part={{part}}")),
        before
    );
    let answer = desk.send(&format!("{path}/files"), json!({}), "sources.bib", b"@a{b}");
    let content = &Desk::answered(&answer)[0]["content"];
    assert_eq!(desk.content(project, content), "@a{b}");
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
    let text = desk.whole(&format!(
        "{path}/versions/{version}/text?path=sources.bib&part={{part}}"
    ));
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
    let text = desk.whole(&format!(
        "{path}/versions/{version}/text?path=sources.bib&part={{part}}"
    ));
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
    assert_eq!(
        desk.whole(&format!("{path}/entries/{sources}?part={{part}}")),
        "@a{b}"
    );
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

#[test]
fn a_large_new_text_comes_into_the_room_by_the_server() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    let words = "A long line about the quay.\n".repeat(5000);
    desk.send(
        &format!("{path}/files"),
        json!({}),
        "long.tex",
        words.as_bytes(),
    );
    let entry = desk.entry(project, "long.tex");
    assert!(
        desk.state(project)["files"]
            .get(entry.to_string())
            .is_none()
    );
    let answer = desk.post(&format!("{path}/entries/{entry}/bring"), json!({}));
    assert_eq!(answer, Answer::Done);
    assert_eq!(desk.state(project)["files"][entry.to_string()], words);
}

#[test]
fn a_very_long_text_is_kept_copied_and_brought_back_whole() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    let words = "Häfen und Schiffe, viele.\n".repeat(60_000);
    let files = json!({});
    let answer = desk.send(
        &format!("{path}/files"),
        files,
        "long.tex",
        words.as_bytes(),
    );
    assert_eq!(Desk::answered(&answer), json!([]));
    let entry = desk.entry(project, "long.tex");
    desk.post(&format!("{path}/entries/{entry}/bring"), json!({}));
    assert_eq!(desk.state(project)["files"][entry.to_string()], words);
    let longer = format!("{words}The end.");
    desk.typed(project, "1", json!({entry.to_string(): longer}));
    assert_eq!(desk.post(&format!("{path}/keep"), json!({})), Answer::Done);
    let version = desk.data(&format!("{path}/versions"))["versions"][0]["id"].clone();
    let at = format!("{path}/versions/{version}/text?path=long.tex&part={{part}}");
    assert_eq!(desk.whole(&at), longer);
    desk.typed(project, "1", json!({entry.to_string(): "short"}));
    let back = json!({"version": version, "path": "long.tex"});
    assert_eq!(desk.post(&format!("{path}/restore"), back), Answer::Done);
    assert_eq!(desk.state(project)["files"][entry.to_string()], longer);
    let copy = Desk::made(&desk.post(&format!("{path}/copy"), json!({"title": "Copy"})));
    let entry = desk.entry(copy, "long.tex");
    assert_eq!(desk.state(copy)["files"][entry.to_string()], longer);
}

#[test]
fn a_text_that_is_not_all_there_yet_is_not_written_over_the_whole_one() {
    let mut desk = Desk::start();
    let project = desk.project("article");
    let path = format!("/projects/{project}");
    let entry = desk.entry(project, "sources.bib");
    let at = format!("{path}/entries/{entry}?part={{part}}");
    let whole = desk.whole(&at);
    let state = json!({"files": {entry.to_string(): "@bo"}, "partly": [entry.to_string()]});
    desk.stored(project, "1", state);
    assert_eq!(desk.whole(&at), whole);
    let answer = desk.post(&format!("{path}/entries/{entry}/bring"), json!({}));
    assert_eq!(answer, Answer::Done);
    assert_eq!(desk.state(project)["files"][entry.to_string()], whole);
}

#[test]
fn two_pictures_of_the_same_name_both_stay() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let at = format!("/projects/{project}/pictures");
    let mut paths = Vec::new();
    for name in ["quay.png", "Quay.png", "quay.png"] {
        let answer = desk.send(&at, json!({"folder": "figures"}), name, b"\x89PNG\0");
        paths.push(Desk::answered(&answer));
    }
    assert_eq!(
        json!(paths),
        json!([
            "figures/quay.png",
            "figures/Quay-2.png",
            "figures/quay-3.png"
        ])
    );
}
