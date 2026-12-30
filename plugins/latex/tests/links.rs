use acloud::pages::Answer;
use acloud::prelude::Grantee;
use acloud::serde_json::{Value, json};

use crate::kit::Desk;

fn linked(desk: &mut Desk, name: &str, content: &[u8]) -> (i64, String) {
    let project = desk.project("blank");
    let file = {
        let mut held = desk.app.stand_ins();
        let file = held.add_file(None, name, content);
        held.give_file("1", &file, false);
        file
    };
    let input = json!({"file": file, "folder": "figures"});
    let taken = desk.post(&format!("/projects/{project}/from-files"), input);
    assert_eq!(taken, Answer::Done);
    (project, file)
}

fn entry(desk: &mut Desk, project: i64, path: &str) -> Value {
    let props = desk.props(&format!("/projects/{project}"));
    let entries = props["entries"].as_array().expect("entries").clone();
    let found = entries.into_iter().find(|entry| entry["path"] == path);
    found.expect("the file is there")
}

#[test]
fn a_picture_from_files_is_linked_and_follows_its_file() {
    let mut desk = Desk::start();
    let (project, file) = linked(&mut desk, "quay.png", b"first");
    let first = entry(&mut desk, project, "figures/quay.png");
    assert_eq!(first["kind"], "linked");
    assert_eq!(first["linked"], json!(file));
    assert_eq!(first["size"], 5);
    assert_eq!(first["called"], "quay.png");
    desk.app.stand_ins().write_file(&file, b"second");
    let second = entry(&mut desk, project, "figures/quay.png");
    assert_eq!(second["size"], 6);
    assert_ne!(second["blob"], first["blob"]);
    desk.app.stand_ins().remove_file(&file);
    let gone = entry(&mut desk, project, "figures/quay.png");
    assert_eq!(
        (&gone["blob"], &gone["linked"]),
        (&Value::Null, &Value::Null)
    );
}

#[test]
fn a_linked_file_is_seen_only_by_whom_files_lets() {
    let mut desk = Desk::start();
    let (project, file) = linked(&mut desk, "refs.bib", b"@book{a}");
    desk.shared(project, "2", "edit");
    let path = format!("/projects/{project}");
    let hidden = entry(desk.ben(), project, "figures/refs.bib");
    assert_eq!(hidden["blob"], Value::Null);
    assert_eq!(hidden["linked"], Value::Null);
    assert_eq!(hidden["called"], Value::Null);
    assert_eq!(hidden["size"], 0);
    let id = hidden["id"].clone();
    let own = desk.post(&format!("{path}/entries/{id}/own"), json!({}));
    assert!(matches!(own, Answer::Invalid(_)), "{own:?}");

    let ben = Grantee::User("2".to_owned());
    desk.app.stand_ins().share_file(&file, ben, false);
    let seen = entry(&mut desk, project, "figures/refs.bib");
    assert_eq!(seen["linked"], json!(file));
}

#[test]
fn a_link_becomes_a_file_of_the_project_and_comes_back_from_a_version() {
    let mut desk = Desk::start();
    let (project, file) = linked(&mut desk, "refs.bib", b"@book{a}");
    let path = format!("/projects/{project}");
    let id = entry(&mut desk, project, "figures/refs.bib")["id"].clone();
    let own = desk.post(&format!("{path}/entries/{id}/own"), json!({}));
    assert_eq!(own, Answer::Done);
    let text = entry(&mut desk, project, "figures/refs.bib");
    assert_eq!(text["kind"], "text");
    let at = format!("{path}/entries/{}?part={{part}}", text["id"]);
    assert_eq!(desk.whole(&at), "@book{a}");

    let version = desk.data(&format!("{path}/versions"))["versions"][0]["id"].clone();
    let told = desk.data(&format!("{path}/versions/{version}")).to_string();
    assert!(
        told.contains("figures/refs.bib") && !told.contains("linked\":\""),
        "{told}"
    );
    let back = json!({"version": version, "path": "figures/refs.bib"});
    assert_eq!(desk.post(&format!("{path}/restore"), back), Answer::Done);
    let again = entry(&mut desk, project, "figures/refs.bib");
    assert_eq!(
        (&again["kind"], &again["linked"]),
        (&json!("linked"), &json!(file))
    );
    let copy = Desk::made(&desk.post(&format!("{path}/copy"), json!({"title": "Copy"})));
    let copied = entry(&mut desk, copy, "figures/refs.bib");
    assert_eq!(copied["kind"], "linked");
}

#[test]
fn a_link_is_as_small_as_a_copy_has_to_be() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let file = {
        let mut held = desk.app.stand_ins();
        let file = held.add_file(None, "poster.pdf", &vec![b' '; 64 * 1024 * 1024 + 1]);
        held.give_file("1", &file, false);
        file
    };
    let input = json!({"file": file, "folder": ""});
    let taken = desk.post(&format!("/projects/{project}/from-files"), input);
    assert!(matches!(taken, Answer::Invalid(_)), "{taken:?}");
    assert!(!desk.paths(project).contains(&"poster.pdf".to_owned()));
}
