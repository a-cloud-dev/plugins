use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Desk, zipped};

const MAIN: &[u8] = b"\\documentclass{article}\n\\begin{document}\nHi\n\\end{document}\n";

fn bring(desk: &mut Desk, name: &str, bytes: &[u8]) -> Answer {
    desk.app.stand_ins().attach(name, "application/zip", bytes);
    desk.post("/projects/zip", json!({}))
}

#[test]
fn a_zip_becomes_a_project_with_its_folders_and_pictures() {
    let mut desk = Desk::start();
    let picture = vec![7; 900_000];
    let bytes = zipped(&[
        ("main.tex", MAIN),
        ("figures/quay.png", &picture),
        ("chapters/one.tex", "Grüße".as_bytes()),
        ("main.aux", b"left behind"),
    ]);
    let project = Desk::made(&bring(&mut desk, "Harbour report.zip", &bytes));
    let shown = desk.props(&format!("/projects/{project}"));
    assert_eq!(shown["title"], "Harbour report");
    assert_eq!(shown["main"], "main.tex");
    assert_eq!(
        desk.paths(project),
        [
            "chapters",
            "chapters/one.tex",
            "figures",
            "figures/quay.png",
            "main.tex"
        ]
    );
    let blob = shown["entries"][3]["blob"]
        .as_str()
        .expect("a blob")
        .to_owned();
    let held = desk.app.stand_ins();
    let (content, is_kept) = held.blob(&blob).expect("the picture is held");
    assert_eq!(content, picture);
    assert!(is_kept);
}

#[test]
fn a_folder_around_everything_is_left_out() {
    let mut desk = Desk::start();
    let bytes = zipped(&[("paper/main.tex", MAIN), ("paper/a/b.tex", b"b")]);
    let project = Desk::made(&bring(&mut desk, "paper.zip", &bytes));
    assert_eq!(desk.paths(project), ["a", "a/b.tex", "main.tex"]);
}

#[test]
fn old_letters_become_readable() {
    let mut desk = Desk::start();
    let bytes = zipped(&[("main.tex", MAIN), ("old.tex", b"M\xfcnchen\r\nHafen")]);
    let project = Desk::made(&bring(&mut desk, "old.zip", &bytes));
    let old = desk.entry(project, "old.tex");
    assert_eq!(
        desk.state(project)["files"][old.to_string()],
        "München\nHafen"
    );
}

#[test]
fn a_path_out_of_the_project_is_left_out_and_counted() {
    let mut desk = Desk::start();
    let bytes = zipped(&[("main.tex", MAIN), ("../../secret.tex", b"x")]);
    let answer = bring(&mut desk, "odd.zip", &bytes);
    let project = Desk::made(&answer);
    assert_eq!(
        answer,
        Answer::Redirect(format!("/projects/{project}?left=1"))
    );
    assert_eq!(desk.paths(project), ["main.tex"]);
}

#[test]
fn what_is_no_zip_is_refused_in_plain_words() {
    let mut desk = Desk::start();
    let answer = bring(&mut desk, "main.zip", b"not a zip at all");
    assert!(
        format!("{answer:?}").contains("zip file that can be read"),
        "{answer:?}"
    );
}

#[test]
fn umlauts_in_the_names_of_old_zip_files_are_read() {
    let mut desk = Desk::start();
    let mut bytes = zipped(&[("main.tex", MAIN), ("Gr#ba.tex", b"x")]);
    for at in 0..bytes.len() - 5 {
        if bytes[at..].starts_with(b"Gr#ba") {
            bytes[at + 2..at + 4].copy_from_slice(b"\x81\xe1");
        }
    }
    let project = Desk::made(&bring(&mut desk, "old.zip", &bytes));
    assert_eq!(desk.paths(project), ["Grüßa.tex", "main.tex"]);
}

#[test]
fn a_name_from_the_root_and_a_second_one_that_differs_in_case_are_counted() {
    let mut desk = Desk::start();
    let bytes = zipped(&[
        ("main.tex", MAIN),
        ("/etc/a.tex", b"x"),
        ("b.tex", b"one"),
        ("B.tex", b"two"),
    ]);
    let answer = bring(&mut desk, "odd.zip", &bytes);
    let project = Desk::made(&answer);
    assert_eq!(
        answer,
        Answer::Redirect(format!("/projects/{project}?left=2"))
    );
    assert_eq!(desk.paths(project), ["b.tex", "main.tex"]);
}

#[test]
fn a_word_or_markdown_file_begins_a_project_that_holds_it_untouched() {
    let mut desk = Desk::start();
    let word = zipped(&[("word/document.xml", b"<w:document/>")]);
    for (name, title, bytes) in [
        ("Tide report.docx", "Tide report", word.as_slice()),
        ("Notes.md", "Notes", b"# Quay".as_slice()),
    ] {
        let project = Desk::made(&bring(&mut desk, name, bytes));
        let shown = desk.props(&format!("/projects/{project}"));
        assert_eq!(
            (&shown["title"], &shown["main"]),
            (&json!(title), &json!(""))
        );
        assert_eq!(desk.paths(project), [name]);
    }
}

#[test]
fn what_is_too_much_for_one_request_is_unpacked_later() {
    let mut desk = Desk::start();
    let large = vec![b'x'; 10_000_000];
    let files = [
        ("a/main.tex", b"\\documentclass{article}".as_slice()),
        ("a/one.pdf", &large),
        ("a/pictures/two.pdf", &large),
        ("a/.hidden/three.pdf", &large),
    ];
    let answer = desk.send("/projects/zip", json!({}), "Thesis.zip", &zipped(&files));
    let project = Desk::made(&answer);
    assert_eq!(desk.paths(project), ["Thesis.zip", "main.tex", "one.pdf"]);
    let zip = desk.entry(project, "Thesis.zip");
    let to = Answer::Redirect(format!("/projects/{project}?unpack={zip}"));
    assert_eq!(answer, to);
    let path = format!("/projects/{project}/zip/{zip}");
    assert_eq!(
        desk.data(&path),
        json!([{"order": 2, "path": "pictures/two.pdf"}])
    );
    assert_eq!(desk.post(&path, json!({"on": true})), Answer::Done);
    assert_eq!(desk.paths(project).len(), 3);
    let folder = json!({"folder": "pictures"});
    let put = desk.send(
        &format!("/projects/{project}/pictures"),
        folder,
        "two.pdf",
        b"x",
    );
    assert!(matches!(put, Answer::Data(_)), "{put:?}");
    assert_eq!(desk.data(&path), json!([]));
    assert_eq!(desk.post(&path, json!({"on": true})), Answer::Done);
    assert_eq!(
        desk.paths(project),
        ["main.tex", "one.pdf", "pictures", "pictures/two.pdf"]
    );
    let versions = desk.data(&format!("/projects/{project}/versions"));
    let last = versions["versions"][0]["id"].as_i64().expect("a version");
    let kept = desk.data(&format!("/projects/{project}/versions/{last}"));
    assert!(kept.to_string().contains("Thesis.zip"), "{kept}");
}

#[test]
fn an_address_starts_work_only_for_who_has_just_made_the_project() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let at = format!("/projects/{project}?unpack=7&fetches=true");
    let started = |props: Value| (props["unpack"].clone(), props["fetches"].clone());
    assert_eq!(started(desk.props(&at)), (json!(7), json!(true)));
    let input = json!({"id": "user:2", "role": "edit"});
    desk.put(&format!("/projects/{project}/sharing"), input);
    let none = (Value::Null, json!(false));
    assert_eq!(started(desk.ben().props(&at)), none);
    desk.ada();
    desk.count("UPDATE project SET created_at = now() - interval '11 minutes' RETURNING id");
    assert_eq!(started(desk.props(&at)), none);
}
