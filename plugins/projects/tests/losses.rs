use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::common::jira::{self, row, with, written};
use crate::common::*;

fn preview(w: &mut World, key: &str, body: Value) -> Value {
    w.send(&format!("/{key}/import/columns"), body)
}

fn told(found: &Value) -> Vec<(u64, String)> {
    let notes = found["notes"].as_array().unwrap().iter();
    notes
        .map(|note| {
            let message = note["message"].as_str().unwrap().to_owned();
            (note["row"].as_u64().unwrap(), message)
        })
        .collect()
}

fn both(w: &mut World, key: &str, file: &str) -> Vec<(u64, String)> {
    let before = told(&preview(w, key, json!({"csv": file})));
    let done = w.send(
        &format!("/{key}/import"),
        json!({"csv": file, "statuses": true}),
    );
    assert_eq!(done["failed"], json!([]), "{done}");
    let after = told(&done);
    for one in &before {
        assert!(after.contains(one), "{one:?} is missing in {after:?}");
    }
    before
}

fn world() -> World {
    let mut w = World::new();
    w.project("PIER");
    w.member("PIER", BEN, "member");
    w
}

#[test]
fn an_export_with_all_columns_comes_over_and_names_its_files() {
    let mut w = world();
    let before = both(&mut w, "PIER", &jira::export());
    assert_eq!(before.len(), 1, "{before:?}");
    assert!(before[0].1.starts_with("One file is named"), "{before:?}");
    assert_eq!(before[0].0, 0);
    assert_eq!(
        w.found("parent = PIER-1 ORDER BY key ASC"),
        ["PIER-2", "PIER-3"]
    );
    assert_eq!(
        w.found("created = 2025-03-02 AND due = 2025-05-02 AND labels = north"),
        ["PIER-2"]
    );
    let shown = w.read("/PIER/issues/PIER-2");
    assert_eq!(shown["originalEstimate"], 77);
    assert_eq!(shown["comments"].as_array().unwrap().len(), 2);
    let link = &shown["webLinks"][0];
    assert_eq!(link["title"], "crack; north side.jpg");
    assert!(link["url"].as_str().unwrap().ends_with("/20001"), "{link}");
}

#[test]
fn numbers_as_months_are_proven_by_the_file_or_asked() {
    let mut w = world();
    let dated = |key, created: &str| {
        let rest = [("Created", created), ("Updated", ""), ("Last Viewed", "")];
        with(row(key, "Task", "Dated"), &rest)
    };
    let proven = written(&[dated(1, "6/21/2025 10:30"), dated(2, "6/5/2025 10:30")]);
    assert_eq!(both(&mut w, "PIER", &proven), []);
    assert_eq!(w.found("created = 2025-06-05"), ["PIER-2"]);

    w.project("ASK");
    let open = written(&[dated(1, "6/5/2025 10:30")]);
    let asked = preview(&mut w, "ASK", json!({"csv": open}));
    assert_eq!(asked["openDate"], "6/5/2025 10:30");
    assert_eq!(w.app.post("/ASK/import", &json!({"csv": open})).status, 422);
    let answered = json!({"csv": open, "dates": "day"});
    assert_eq!(
        preview(&mut w, "ASK", answered.clone())["openDate"],
        Value::Null
    );
    w.send("/ASK/import", answered);
    assert_eq!(w.found("project = ASK AND created = 2025-05-06").len(), 1);
}

#[test]
fn what_nobody_can_read_is_told_by_its_line() {
    let mut w = world();
    let file = written(&[
        row(1, "Task", "Fine"),
        with(
            row(2, "Task", "Broken"),
            &[
                ("Created", "last spring"),
                ("Due date", "soon"),
                ("Comment", "yesterday;712020:ben-account;Wet"),
                ("Attachment", "plan.pdf"),
            ],
        ),
    ]);
    let before = both(&mut w, "PIER", &file);
    for words in ["last spring", "soon", "yesterday", "plan.pdf"] {
        let line = before
            .iter()
            .find(|(_, message)| message.contains(&format!("“{words}”")));
        assert_eq!(line.map(|(row, _)| *row), Some(3), "{words}: {before:?}");
    }
    w.app.set_language("de");
    w.project("NEU");
    let german = told(&preview(&mut w, "NEU", json!({"csv": file})));
    for words in ["last spring", "soon", "yesterday", "plan.pdf"] {
        let has_words = |(_, message): &(u64, String)| message.contains(&format!("„{words}“"));
        assert!(german.iter().any(has_words), "{words}: {german:?}");
    }
    w.app.set_language("en");
    let logged = "Summary,Issue key,Log Work\nRope,PIER-5,knots;soon;ben;3600\nBuoy,PIER-6,;01/Mar/25 9:00 AM;ben;20\n";
    let before = both(&mut w, "PIER", logged);
    assert_eq!(before.len(), 1, "{before:?}");
    assert!(before[0].0 == 2 && before[0].1.contains("knots;soon"));
    let shown = w.read("/PIER/issues/PIER-6");
    assert_eq!(shown["worklogs"][0]["minutes"], 1);
}

#[test]
fn an_issue_with_a_new_number_is_found_by_its_old_key() {
    let mut w = world();
    w.issue("PIER", "Here before");
    let before = both(&mut w, "PIER", &jira::export());
    assert!(before[0].1.contains("new numbers"), "{before:?}");
    assert_eq!(w.found("text ~ \"PIER-3\""), ["PIER-4"]);

    w.project("QUAY");
    w.issue("QUAY", "Here before");
    let other = jira::export().replace("PIER-", "DOCK-");
    both(&mut w, "QUAY", &other);
    let hits = w.read("/quick?q=dock-2");
    assert_eq!(hits[0]["key"], "QUAY-3", "{hits}");
    let old = w.app.visit(Method::Get, "/DOCK/issues/DOCK-2", &json!({}));
    assert!(matches!(old, Answer::Redirect(to) if to.contains("QUAY-3")));
    w.act(MIA);
    assert_eq!(w.read("/quick?q=dock-2"), json!([]));
    let old = w.app.visit(Method::Get, "/DOCK/issues/DOCK-2", &json!({}));
    assert!(matches!(old, Answer::NotFound));
}

#[test]
fn long_talks_come_whole_and_the_rest_is_told() {
    let mut w = world();
    let talk = |n: usize| {
        let head = vec!["Comment"; n].join(",");
        let cells: Vec<String> = (0..n)
            .map(|at| format!("01/Mar/25 {}:{:02} AM;ben;Word {at}", at / 60, at % 60))
            .collect();
        format!(
            "Summary,Issue key,{head}\nTalk,PIER-{n},{}\n",
            cells.join(",")
        )
    };
    assert_eq!(both(&mut w, "PIER", &talk(180)), []);
    let shown = w.read("/PIER/issues/PIER-180");
    assert_eq!(shown["comments"].as_array().unwrap().len(), 180);
    let before = both(&mut w, "PIER", &talk(503));
    assert!(before[0].1.contains("The 3 oldest comments"), "{before:?}");
}

#[test]
fn the_newest_words_are_shown_when_there_are_very_many() {
    let mut w = world();
    let head = vec!["Comment"; 500].join(",");
    let cells = vec!["01/Mar/25 9:00 AM;ben;Old"; 500].join(",");
    let file = format!("Summary,Issue key,{head}\nTalk,PIER-1,{cells}\n");
    w.send("/PIER/import", json!({"csv": file}));
    let id = w.read("/PIER/issues/PIER-1")["issue"]["id"].clone();
    w.send(
        &format!("/issue/{id}/comments"),
        json!({"body": doc("New")}),
    );
    let shown = w.read("/PIER/issues/PIER-1");
    let last = shown["comments"].as_array().unwrap().last().unwrap();
    assert_eq!(last["bodyText"], "New");
}

#[test]
fn unknown_types_are_guessed_and_can_be_put_on_another_level() {
    let mut w = world();
    let below = |key, kind: &str, parent: &str| with(row(key, kind, kind), &[("Parent", parent)]);
    let file = written(&[
        row(1, "Epik", "Epik"),
        below(2, "Görev", "10401"),
        below(3, "Alt görev", "10402"),
        row(4, "Spike", "Spike"),
    ]);
    let found = preview(&mut w, "PIER", json!({"csv": file}));
    let guessed = json!([
        {"name": "Epik", "level": 0}, {"name": "Görev", "level": 1},
        {"name": "Alt görev", "level": 2}, {"name": "Spike", "level": 1}
    ]);
    assert_eq!(found["types"], guessed);
    let types = json!([{"name": "Spike", "level": 0}]);
    let body = json!({"csv": file, "statuses": true, "types": types});
    let done = w.send("/PIER/import", body);
    assert_eq!(done["notes"], json!([]), "{done}");
    assert_eq!(w.found("parent = PIER-1"), ["PIER-2"]);
    assert_eq!(w.found("parent = PIER-2"), ["PIER-3"]);
    let held = w.config("PIER")["types"].as_array().unwrap().clone();
    let spike = held.iter().find(|kind| kind["name"] == "Spike").unwrap();
    assert_eq!(spike["level"], 0);
}

#[test]
fn the_longest_file_is_looked_at_and_a_talkative_piece_is_imported() {
    let mut w = world();
    let line = "Rope,3/4/2025 1:15 PM,4/2/2025 9:05 AM\n";
    let file = format!("Summary,Created,Updated\n{}", line.repeat(5000));
    let found = preview(&mut w, "PIER", json!({"csv": file}));
    let told = (&found["rows"], &found["notes"]);
    assert_eq!(told, (&json!(5000), &json!([])));
    assert_eq!(found["openDate"], "3/4/2025 1:15 PM");
    let body = json!({"csv": file, "dates": "day", "statuses": true});
    assert_eq!(w.send("/PIER/import", body)["created"], 200);

    let (comments, times) = (
        vec!["Comment"; 25].join(","),
        vec!["Log Work"; 15].join(","),
    );
    let said = vec!["01/Mar/25;ben;Dry"; 25].join(",");
    let work = vec!["k;01/Mar/25;ben;60"; 15].join(",");
    let line = format!("Talk,{said},{work}\n");
    let file = format!("Summary,{comments},{times}\n{}", line.repeat(200));
    let done = w.send("/PIER/import", json!({"csv": file}));
    assert_eq!(done["created"], 200, "{done}");
}
