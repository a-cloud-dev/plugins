use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, PICTURE, finished, is_refused, said};

fn open(forms: &mut Forms, rules: Value) -> i64 {
    let form = forms.form_of(json!([
        {"id": "a", "kind": "short", "title": "Name?"},
        {"id": "b", "kind": "one", "title": "Day?", "options": [{"id": "x", "text": "Friday"}, {"id": "y", "text": "Sunday"}]},
        {"id": "c", "kind": "file", "title": "Proof"}
    ]));
    finished(&forms.put(&format!("/forms/{form}/rules"), rules));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": true})));
    form
}

fn answer(forms: &mut Forms, form: i64, names: bool, day: &str) {
    let values = json!({"a": {"text": "Lea"}, "b": {"picks": [day]}});
    said(&forms.post(
        &format!("/f/{form}"),
        json!({"names": names, "values": values}),
    ));
}

fn with_file(forms: &mut Forms, form: i64) {
    let blob = forms
        .app
        .stand_ins()
        .attach("pass.pdf", "application/pdf", b"%PDF made up");
    let values = json!({"c": {"files": [{"id": blob.id, "name": "pass.pdf", "size": 12}]}});
    said(&forms.post(
        &format!("/f/{form}"),
        json!({"names": true, "values": values}),
    ));
}

fn folder(forms: &mut Forms) -> String {
    let mut held = forms.app.stand_ins();
    let folder = held.add_folder(None, "Festival");
    held.give_file("1", &folder, true);
    folder
}

fn kinds(forms: &mut Forms) -> Vec<(Vec<String>, String)> {
    let held = forms.app.stand_ins();
    let sent = held.notifications.iter();
    sent.map(|(to, one)| (to.clone(), one.kind.clone()))
        .collect()
}

#[test]
fn the_table_in_files_follows_the_answers_and_stays_the_same_file() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    let folder = folder(&mut forms);
    answer(&mut forms, form, true, "x");
    with_file(&mut forms, form);
    let path = format!("/forms/{form}/table");
    let made = said(&forms.post(&path, json!({"folder": folder, "files": true})));
    let node = made["node"].as_str().expect("a file").to_owned();
    assert_eq!(made["name"], "Harbour day.xlsx");
    let list = format!("/forms/{form}/answers?part=list");
    assert_eq!(forms.props(&list)["linked"]["stale"], false);
    answer(&mut forms, form, true, "y");
    assert_eq!(forms.props(&list)["linked"]["stale"], true);
    assert_eq!(said(&forms.put(&path, json!({})))["node"], node);
    assert_eq!(forms.props(&list)["linked"]["stale"], false);
    assert_eq!(forms.app.stand_ins().file_versions(&node).len(), 2);
    let copies: (i64,) = forms
        .app
        .run(|| acloud::db::statement(r#"SELECT count(*) FROM "copied""#).one())
        .expect("the query runs")
        .expect("a row");
    assert_eq!(copies.0, 1, "a file of an answer is copied once");
    forms.app.stand_ins().remove_file(&node);
    assert_eq!(forms.props(&list)["linked"], Value::Null);
}

#[test]
fn nobody_saves_answers_they_may_not_see() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    let folder = folder(&mut forms);
    forms.ben();
    let place = json!({"folder": folder, "kind": "csv", "files": false});
    for (path, input) in [("save", &place), ("table", &place)] {
        let answer = forms.post(&format!("/forms/{form}/{path}"), input.clone());
        assert_eq!(answer, Answer::NotFound);
    }
    let tell = forms.put(&format!("/forms/{form}/tell"), json!({"tell": "each"}));
    assert_eq!(tell, Answer::NotFound);
}

#[test]
fn a_new_answer_is_told_at_once_or_once_a_day() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    let tell = format!("/forms/{form}/tell");
    finished(&forms.put(&tell, json!({"tell": "each"})));
    forms.ben();
    answer(&mut forms, form, true, "x");
    assert_eq!(
        kinds(&mut forms),
        [(vec!["1".to_owned()], "answer".to_owned())]
    );
    forms.ada();
    finished(&forms.put(&tell, json!({"tell": "daily"})));
    forms.ben();
    answer(&mut forms, form, true, "x");
    assert_eq!(kinds(&mut forms).len(), 1);
    forms.app.run_job("tell_daily", "").expect("the job runs");
    forms.app.run_job("tell_daily", "").expect("the job runs");
    assert_eq!(kinds(&mut forms).len(), 2, "nothing new is told twice");
}

#[test]
fn without_names_new_answers_are_told_from_five_on() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({"names": false}));
    let tell = format!("/forms/{form}/tell");
    assert!(is_refused(&forms.put(&tell, json!({"tell": "each"}))));
    finished(&forms.put(&tell, json!({"tell": "daily"})));
    for _ in 0..4 {
        answer(&mut forms, form, false, "x");
    }
    forms.app.run_job("tell_daily", "").expect("the job runs");
    assert!(kinds(&mut forms).is_empty());
    answer(&mut forms, form, false, "x");
    forms.app.run_job("tell_daily", "").expect("the job runs");
    assert_eq!(kinds(&mut forms).len(), 1);
}

#[test]
fn a_filter_counts_only_what_fits() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    for day in ["x", "y", "x"] {
        answer(&mut forms, form, true, day);
    }
    let shown = forms.props(&format!("/forms/{form}/answers?item=b&is=x"));
    assert_eq!(shown["summary"][0]["answered"], 2);
    let list = forms.props(&format!("/forms/{form}/answers?part=list&item=b&is=y"));
    assert_eq!(list["total"], 1);
}

#[test]
fn a_question_with_answers_keeps_its_sort() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    let path = format!("/forms/{form}/paper");
    let turned = json!({"put": [{"id": "a", "kind": "stars", "title": "Name?", "high": 5}]});
    answer(&mut forms, form, true, "x");
    assert!(is_refused(&forms.put(&path, turned)));
    let longer = json!({"put": [{"id": "a", "kind": "long", "title": "Name?"}]});
    said(&forms.put(&path, longer));
}

#[test]
fn what_is_saved_or_loaded_follows_the_filter() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    let folder = folder(&mut forms);
    for day in ["x", "y", "y"] {
        answer(&mut forms, form, true, day);
    }
    let place = json!({"folder": folder, "kind": "csv", "item": "b", "is": "y"});
    let kept = said(&forms.post(&format!("/forms/{form}/save"), place));
    let node = kept["node"].as_str().expect("a file").to_owned();
    let versions = forms.app.stand_ins().file_versions(&node);
    let text = String::from_utf8(versions[0].clone()).expect("text");
    assert_eq!(text.matches("Sunday").count(), 2);
    assert!(!text.contains("Friday"));
    let shown = forms.props(&format!(
        "/forms/{form}/answers?part=list&from=1&item=b&is=y"
    ));
    assert_eq!(shown["rows"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_picture_from_files_is_copied_for_those_who_may_read_it() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    let (picture, text) = {
        let mut held = forms.app.stand_ins();
        let picture = held.add_file(None, "coast.PNG", PICTURE);
        let text = held.add_file(None, "list.txt", b"made up");
        held.give_file("1", &picture, false);
        held.give_file("1", &text, false);
        (picture, text)
    };
    let path = format!("/forms/{form}/pictures/taken");
    let added = said(&forms.post(&path, json!({ "file": picture })));
    assert!(added["picture"].is_number());
    assert!(is_refused(&forms.post(&path, json!({ "file": text }))));
    let hidden = forms.app.stand_ins().add_file(None, "other.png", PICTURE);
    assert_eq!(
        forms.post(&path, json!({ "file": hidden })),
        Answer::NotFound
    );
}

fn many_more(forms: &mut Forms, count: u32) {
    let numbers = acloud::prelude::Json((0..count).collect::<Vec<u32>>());
    let copy = || {
        acloud::db::statement(
            r#"INSERT INTO "answer" ("form", "code", "given", "by_hand", "state", "rev", "shown")
               SELECT "form", "code" || '-' || "n", "given", "by_hand", "state", "rev", "shown"
               FROM "answer", jsonb_array_elements_text($1::jsonb) AS "n""#,
        )
        .bind(numbers.clone())
        .execute()
    };
    forms.app.run(copy).expect("more answers");
}

#[test]
fn what_is_too_much_for_one_file_is_said_before() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    let path = format!("/forms/{form}/export/fits");
    let long = json!({"a": {"text": "ä".repeat(200)}, "b": {"picks": ["x"]}});
    said(&forms.post(
        &format!("/f/{form}"),
        json!({"names": true, "values": long}),
    ));
    many_more(&mut forms, 5000);
    assert_eq!(said(&forms.get(&path)), json!(true));
    many_more(&mut forms, 2);
    assert!(is_refused(&forms.get(&path)));
    assert!(is_refused(
        &forms.get(&format!("/forms/{form}/export?kind=csv"))
    ));
    assert_eq!(
        said(&forms.get(&format!("{path}?item=b&is=y"))),
        json!(true)
    );
    let page = forms.props(&format!("/forms/{form}/answers"));
    assert_eq!(page["total"], json!(15_003));
    assert_eq!(page["summary"][1]["bars"][0]["count"], json!(15_003));
}
