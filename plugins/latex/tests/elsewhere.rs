use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Desk, zipped};

fn found(desk: &mut Desk, words: &str) -> Vec<String> {
    desk.app.run_jobs().expect("the jobs run");
    let words = words.to_owned();
    let hits = desk.app.run(move || acloud::search::find(&words, None, 50));
    let hits = hits.expect("the search answers");
    hits.into_iter().map(|hit| hit.title).collect()
}

fn sent(desk: &mut Desk) -> Vec<Value> {
    let mut held = desk.app.stand_ins();
    let all = held.notifications.drain(..);
    all.map(|(people, note)| json!([note.kind, people, note.path]))
        .collect()
}

fn let_in(desk: &mut Desk, project: i64, person: &str, role: &str) {
    let input = json!({"id": person, "role": role});
    desk.put(&format!("/projects/{project}/sharing"), input);
}

#[test]
fn a_project_is_found_by_its_name_and_its_words() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    let text = "\\section{Tides}\n% secret\nThe \\emph{lighthouse} stands.";
    desk.typed(project, "1", json!({main: text}));
    assert_eq!(found(&mut desk, "lighthouse"), ["Harbour: main.tex"]);
    assert_eq!(found(&mut desk, "tides"), ["Harbour: main.tex"]);
    assert!(found(&mut desk, "secret").is_empty());
    assert!(found(&mut desk, "harbour").contains(&"Harbour".to_owned()));
    desk.ben();
    assert!(found(&mut desk, "lighthouse").is_empty());
}

#[test]
fn what_is_renamed_removed_or_in_the_trash_is_found_so() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let at = format!("/projects/{project}/entries");
    let input = json!({"path": "one.tex", "folder": false, "text": "anchor"});
    desk.post(&at, input);
    let one = desk.entry(project, "one.tex");
    assert_eq!(found(&mut desk, "anchor"), ["Harbour: one.tex"]);
    desk.put(&format!("{at}/{one}"), json!({"path": "two.tex"}));
    assert_eq!(found(&mut desk, "anchor"), ["Harbour: two.tex"]);
    let path = format!("/projects/{project}");
    desk.put(&path, json!({"title": "Quay"}));
    assert_eq!(found(&mut desk, "anchor"), ["Quay: two.tex"]);
    desk.put(&format!("{path}/trashed"), json!({"on": true}));
    assert!(found(&mut desk, "anchor").is_empty());
    assert!(found(&mut desk, "quay").is_empty());
    desk.put(&format!("{path}/trashed"), json!({"on": false}));
    assert_eq!(found(&mut desk, "anchor"), ["Quay: two.tex"]);
    desk.delete(&format!("{at}/{one}"));
    assert!(found(&mut desk, "anchor").is_empty());
}

#[test]
fn the_end_of_a_long_text_is_found_and_leaves_with_it() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let main = desk.entry(project, "main.tex").to_string();
    let long = format!("{} windlass", "word ".repeat(12_000));
    desk.typed(project, "1", json!({main.clone(): long}));
    assert_eq!(found(&mut desk, "windlass").len(), 1);
    desk.typed(project, "1", json!({main: "short"}));
    assert!(found(&mut desk, "windlass").is_empty());
}

#[test]
fn the_whole_index_can_be_read_again() {
    let mut desk = Desk::start();
    for _ in 0..3 {
        desk.project("thesis");
    }
    desk.app.run_jobs().expect("the jobs run");
    let kept = desk.app.stand_ins().search.clone();
    let mut read = Vec::new();
    let mut after = None;
    loop {
        let batch = desk.app.search_entries(after, 7).expect("a part is read");
        read.extend(batch.entries.into_iter().map(|entry| entry.id));
        after = batch.next;
        if after.is_none() {
            break;
        }
    }
    read.sort();
    assert!(read.len() > 6);
    assert!(read.iter().eq(kept.keys()));
}

#[test]
fn who_is_mentioned_or_answered_is_told() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let entry = desk.entry(project, "main.tex");
    let_in(&mut desk, project, "user:2", "comment");
    let at = format!("/projects/{project}/remarks");
    let who = desk.data(&format!("/projects/{project}/people"));
    assert_eq!(who, json!([{"id": "2", "name": "Ben Cole"}]));
    desk.app.stand_ins().notifications.clear();
    let input = json!({"entry": entry, "body": "@Ben Cole look", "people": ["2", "3", "1"]});
    desk.post(&at, input);
    let path = format!("/projects/{project}");
    let first = desk.props(&path)["remarks"][0]["id"].clone();
    let to = format!("{path}?remark={first}");
    assert_eq!(sent(&mut desk), [json!(["mention", ["2"], to])]);
    desk.ben()
        .post(&at, json!({"parent": first, "body": "Done"}));
    assert_eq!(sent(&mut desk), [json!(["answer", ["1"], to])]);
    let input = json!({"parent": first, "body": "Thanks", "people": ["2"]});
    desk.ada().post(&at, input);
    assert_eq!(sent(&mut desk), [json!(["mention", ["2"], to])]);
}

#[test]
fn a_changed_comment_tells_only_who_is_new_in_it() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let entry = desk.entry(project, "main.tex");
    let_in(&mut desk, project, "user:2", "comment");
    let_in(&mut desk, project, "user:3", "view");
    desk.app.stand_ins().notifications.clear();
    let path = format!("/projects/{project}");
    let at = format!("{path}/remarks");
    let input = json!({"entry": entry, "body": "@Ben Cole look", "people": ["2"]});
    desk.post(&at, input);
    let first = desk.props(&path)["remarks"][0]["id"].clone();
    let to = format!("{path}?remark={first}");
    assert_eq!(sent(&mut desk), [json!(["mention", ["2"], to])]);
    let mut change = |people: Value| {
        let input = json!({"body": "Look, both", "people": people});
        desk.ada().put(&format!("{at}/{first}"), input);
        sent(&mut desk)
    };
    assert_eq!(change(json!(["2", "3"])), [json!(["mention", ["3"], to])]);
    assert!(change(json!(["2", "3"])).is_empty());
    assert!(change(json!([])).is_empty());
    assert!(change(json!(["3"])).is_empty());
}

#[test]
fn files_and_zip_files_come_from_files() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let zip = zipped(&[("main.tex", b"\\documentclass{article}")]);
    let (picture, archive) = {
        let mut held = desk.app.stand_ins();
        let picture = held.add_file(None, "quay.png", b"\x89PNG\0");
        let archive = held.add_file(None, "Tides.zip", &zip);
        held.give_file("1", &picture, false);
        held.give_file("1", &archive, false);
        (picture, archive)
    };
    let at = format!("/projects/{project}/from-files");
    let taken = desk.post(&at, json!({"file": picture, "folder": "figures"}));
    assert_eq!(taken, Answer::Done);
    assert!(desk.paths(project).contains(&"figures/quay.png".to_owned()));
    let made = desk.post("/projects/from-files", json!({"file": archive}));
    let made = Desk::made(&made);
    assert_eq!(desk.props(&format!("/projects/{made}"))["title"], "Tides");
    assert_eq!(desk.paths(made), ["main.tex"]);
}

#[test]
fn a_text_from_files_becomes_a_project() {
    let mut desk = Desk::start();
    let text = {
        let mut held = desk.app.stand_ins();
        let text = held.add_file(None, "letter.tex", b"\\documentclass{letter}");
        held.give_file("1", &text, true);
        text
    };
    assert_eq!(desk.props(&format!("/open/{text}"))["name"], "letter.tex");
    let made = desk.post("/projects/from-files", json!({"file": text}));
    let made = Desk::made(&made);
    let props = desk.props(&format!("/projects/{made}"));
    assert_eq!(
        (&props["title"], &props["main"]),
        (&json!("letter"), &json!("letter.tex"))
    );
}

#[test]
fn the_page_is_kept_in_files_and_replaced_there() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let folder = {
        let mut held = desk.app.stand_ins();
        let folder = held.add_folder(None, "papers");
        held.add_file(Some(&folder), "Harbour.pdf", b"of somebody else");
        held.give_file("1", &folder, true);
        folder
    };
    let at = format!("/projects/{project}/pdf");
    let nowhere = desk.send(&at, json!({}), "Harbour.pdf", b"%PDF-1");
    assert!(matches!(nowhere, Answer::Invalid(_)), "{nowhere:?}");
    let first = desk.send(&at, json!({"folder": folder}), "Harbour.pdf", b"%PDF-1");
    assert_eq!(first, Answer::Done);
    let path = format!("/projects/{project}");
    let kept = desk.props(&path)["kept_pdf"].clone();
    assert_eq!(kept["name"], "Harbour 2.pdf");
    desk.send(&at, json!({}), "Harbour.pdf", b"%PDF-2");
    assert_eq!(desk.props(&path)["kept_pdf"], kept);
    let id = kept["file"].as_str().expect("an id").to_owned();
    assert_eq!(desk.app.stand_ins().file_versions(&id).len(), 2);
    desk.app.stand_ins().take_back_file("1", &folder);
    let gone = desk.send(&at, json!({}), "Harbour.pdf", b"%PDF-3");
    assert!(matches!(gone, Answer::Invalid(_)), "{gone:?}");
}

#[test]
fn a_reader_asks_the_owner_once_a_day_for_the_right_to_write() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}/wish");
    desk.ben();
    assert!(matches!(desk.post(&path, json!({})), Answer::NotFound));
    desk.ada();
    let_in(&mut desk, project, "user:2", "view");
    sent(&mut desk);
    desk.post(&path, json!({}));
    assert!(sent(&mut desk).is_empty());
    desk.ben();
    desk.post(&path, json!({}));
    desk.post(&path, json!({}));
    let at = format!("/projects/{project}?shares=true");
    assert_eq!(sent(&mut desk), [json!(["wish", ["1"], at.clone()])]);
    assert_eq!(desk.props(&at)["shares"], false);
    assert_eq!(desk.ada().props(&at)["shares"], true);
    let_in(&mut desk, project, "user:2", "edit");
    desk.count("DELETE FROM wish RETURNING id");
    desk.ben().post(&path, json!({}));
    assert!(sent(&mut desk).is_empty());
}
