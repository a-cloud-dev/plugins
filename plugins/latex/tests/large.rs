use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Desk, zipped};

fn large(desk: &mut Desk) -> (i64, String, String) {
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    for number in 0..6 {
        let text = format!("Chapter {number}, größer.\n").repeat(4_000);
        let input = json!({"path": format!("chapter{number}.tex"), "text": text});
        assert_eq!(desk.post(&format!("{path}/entries"), input), Answer::Done);
    }
    let words = "Häfen und Schiffe, viele.\n".repeat(60_000);
    let bytes = words.as_bytes();
    let answer = desk.send(&format!("{path}/files"), json!({}), "long.tex", bytes);
    assert_eq!(Desk::answered(&answer), json!([]));
    (project, path, words)
}

fn text(desk: &mut Desk, project: i64, name: &str) -> String {
    let entry = desk.entry(project, name);
    desk.whole(&format!(
        "/projects/{project}/entries/{entry}?part={{part}}"
    ))
}

fn newest(desk: &mut Desk, path: &str) -> Value {
    desk.data(&format!("{path}/versions"))["versions"][0]["id"].clone()
}

#[test]
fn a_project_of_two_megabytes_goes_through_everything() {
    let mut desk = Desk::start();
    let (project, path, words) = large(&mut desk);
    let kept = desk.post(&format!("{path}/keep"), json!({}));
    assert_eq!(kept, Answer::Done);
    let version = newest(&mut desk, &path);
    let named = desk.post(&format!("{path}/versions"), json!({"label": "Whole"}));
    assert_eq!(named, Answer::Done);

    let long = desk.entry(project, "long.tex");
    desk.post(&format!("{path}/entries/{long}/bring"), json!({}));
    let changed = format!("{words}The end.");
    desk.typed(project, "1", json!({long.to_string(): changed}));
    let since = desk.data(&format!("{path}/versions/{version}/changes"));
    assert_eq!(since["changes"][0]["path"], "long.tex");

    assert_eq!(desk.delete(&format!("{path}/entries/{long}")), Answer::Done);
    let one = json!({"version": version, "path": "long.tex"});
    assert_eq!(desk.post(&format!("{path}/restore"), one), Answer::Done);
    assert!(text(&mut desk, project, "long.tex") == words);

    let chapter = desk.entry(project, "chapter1.tex");
    desk.delete(&format!("{path}/entries/{chapter}"));
    let all = json!({"version": version});
    assert_eq!(desk.post(&format!("{path}/restore"), all), Answer::Done);
    assert!(text(&mut desk, project, "chapter1.tex").starts_with("Chapter 1, größer."));

    let copy = desk.post(&format!("{path}/copy"), json!({"title": "Copy"}));
    let copy = Desk::made(&copy);
    assert!(text(&mut desk, copy, "long.tex") == words);
    desk.app.run_jobs().expect("the search follows");
}

#[test]
fn as_many_files_as_a_project_may_have_go_through_a_version() {
    let mut desk = Desk::start();
    let project = desk.project("blank");
    let path = format!("/projects/{project}");
    let name = |number: usize| format!("{}{number}.tex", "n".repeat(80));
    let names: Vec<String> = (1..=1999).map(name).collect();
    let fill = move || {
        acloud::db::statement(
            "INSERT INTO entry (project, path, kind, body, blob, media_type, size, changed_at)
             SELECT $1, one #>> '{}', CASE WHEN at < 800 THEN 'text' ELSE 'folder' END,
                 CASE WHEN at < 800 THEN one #>> '{}' ELSE '' END, NULL, 'text/plain', 4, now()
             FROM jsonb_array_elements($2) WITH ORDINALITY AS all_names (one, at)",
        )
        .bind(acloud::prelude::Id::from(project))
        .bind(acloud::prelude::Json(names))
        .execute()
    };
    desk.app.run(fill).expect("the files are there");
    let kept = desk.post(&format!("{path}/keep"), json!({}));
    assert_eq!(kept, Answer::Done);
    let version = newest(&mut desk, &path);
    let one = desk.entry(project, &name(7));
    desk.delete(&format!("{path}/entries/{one}"));
    let back = json!({"version": version, "path": name(7)});
    assert_eq!(desk.post(&format!("{path}/restore"), back), Answer::Done);
    let change = move || {
        acloud::db::statement(
            "UPDATE entry SET body = 'new ' || path WHERE project = $1 AND kind = 'text'",
        )
        .bind(acloud::prelude::Id::from(project))
        .execute()
    };
    desk.app.run(change).expect("every text is another");
    let all = json!({"version": version});
    assert_eq!(desk.post(&format!("{path}/restore"), all), Answer::Done);
    assert_eq!(text(&mut desk, project, &name(9)), name(9));
    let copy = desk.post(&format!("{path}/copy"), json!({"title": "Copy"}));
    assert!(Desk::made(&copy) > project);
    let clear = move || {
        acloud::db::statement("DELETE FROM entry WHERE project = $1 AND path <> 'main.tex'")
            .bind(acloud::prelude::Id::from(project))
            .execute()
    };
    desk.app.run(clear).expect("all are gone");
    let all = json!({"version": version});
    assert_eq!(desk.post(&format!("{path}/restore"), all), Answer::Done);
    assert_eq!(desk.paths(project).len(), 2000);
    assert_eq!(text(&mut desk, project, &name(9)), name(9));
    let more = desk.post(&format!("{path}/entries"), json!({"path": "more.tex"}));
    assert!(matches!(more, Answer::Invalid(_)), "{more:?}");
}

#[test]
fn a_zip_with_six_megabytes_of_texts_comes_in_whole() {
    let mut desk = Desk::start();
    let words = "Häfen und Schiffe.\n".repeat(10_000);
    let names: Vec<String> = (0..30).map(|number| format!("part{number}.tex")).collect();
    let files: Vec<(&str, &[u8])> = names
        .iter()
        .map(|name| (name.as_str(), words.as_bytes()))
        .collect();
    let zip = zipped(&files);
    let made = Desk::made(&desk.send("/projects/zip", json!({}), "large.zip", &zip));
    assert_eq!(desk.paths(made).len(), 30);
    assert!(text(&mut desk, made, "part29.tex") == words);
}
