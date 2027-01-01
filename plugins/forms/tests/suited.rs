use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, finished, said};

const ADA: &str = "1";

fn questions() -> Value {
    json!([
        {"id": "d", "kind": "one", "title": "Which day?", "points": 1, "right": ["x"], "correction": "Friday it is",
         "options": [{"id": "x", "text": "Friday"}, {"id": "y", "text": "Sunday"}]},
        {"id": "w", "kind": "short", "title": "Why?"}
    ])
}

fn open(forms: &mut Forms, rules: Value) -> i64 {
    let form = forms.form_of(questions());
    forms.write(form, json!({"head": {"title": "Harbour trip"}}));
    finished(&forms.put(&format!("/forms/{form}/rules"), rules));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    form
}

fn invite(forms: &mut Forms, form: i64, person: &str) {
    let given = json!({"id": person, "role": "fill"});
    said(&forms.put(&format!("/forms/{form}/people"), given));
}

fn answer(forms: &mut Forms, form: i64, names: bool) {
    let sent = json!({"names": names, "values": {"d": {"picks": ["y"]}, "w": {"text": "Sea air"}}});
    said(&forms.post(&format!("/f/{form}"), sent));
}

fn leave(forms: &mut Forms, person: &str, given_to: GivenTo) {
    forms.app.stand_ins().remove_person(person, given_to);
    forms
        .app
        .deliver(PERSON_REMOVED, person)
        .expect("it is settled");
}

#[test]
fn search_finds_a_form_for_those_who_may_see_it_only() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    invite(&mut forms, form, "person-2");
    let (made, fill) = (format!("form-{form}"), format!("fill-{form}"));
    {
        let held = forms.app.stand_ins();
        assert!(held.finds("1", &made));
        assert!(held.finds("2", &fill) && !held.finds("2", &made));
        assert!(!held.finds("3", &fill) && !held.finds("3", &made));
    }
    let batch = forms.app.search_entries(None, 100).expect("a batch");
    let all = format!("{:?}", batch.entries);
    assert_eq!(batch.entries.len(), 2);
    assert!(all.contains("Which day?") && !all.contains("Friday it is"));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "closed"})));
    assert!(!forms.app.stand_ins().finds("2", &fill));
    forms.delete(&format!("/forms/{form}"));
    assert!(!forms.app.stand_ins().finds("1", &made));
}

#[test]
fn an_assistant_reads_only_what_the_person_may() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    invite(&mut forms, form, "person-2");
    forms.ben();
    answer(&mut forms, form, true);
    let which = json!({ "form": form });
    let none = forms.app.tool("list_forms", &json!({})).expect("a list");
    assert_eq!(none.text, "0 forms");
    assert!(forms.app.tool("read_form", &which).is_err());
    assert!(forms.app.tool("read_summary", &which).is_err());
    forms.ada();
    let list = forms
        .app
        .tool("list_forms", &json!({"word": "harbour"}))
        .expect("a list");
    assert!(
        list.text.contains("Harbour trip (open, 1 answers)"),
        "{}",
        list.text
    );
    let read = forms.app.tool("read_form", &which).expect("a form");
    assert!(read.text.contains("Which day?: Friday, Sunday"));
    let summary = forms.app.tool("read_summary", &which).expect("a summary");
    assert!(summary.text.contains("Sunday 1") && summary.text.contains("Sea air"));
    assert!(!summary.text.contains("Ben"));
}

#[test]
fn an_assistant_says_what_waits_and_cannot_do_it() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    invite(&mut forms, form, "person-2");
    forms.ben();
    let found = forms.app.tool("list_waiting", &json!({})).expect("a list");
    assert_eq!(found.text, format!("To fill in: Harbour trip (/f/{form})"));
}

#[test]
fn forms_go_to_the_person_who_takes_over() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    invite(&mut forms, form, "person-3");
    leave(&mut forms, ADA, GivenTo::Person("2".to_owned()));
    forms.ben();
    let shown = forms.props(&format!("/forms/{form}/settings"));
    assert_eq!(shown["frame"]["share"], true);
    assert_eq!(forms.props(&format!("/forms/{form}/answers"))["total"], 0);
    forms.cleo();
    answer(&mut forms, form, true);
    assert_eq!(forms.get(&format!("/forms/{form}")), Answer::NotFound);
}

#[test]
fn what_nobody_else_has_goes_with_the_person() {
    let mut forms = Forms::start();
    let alone = open(&mut forms, json!({}));
    let shared = open(&mut forms, json!({}));
    invite(&mut forms, shared, "person-3");
    leave(&mut forms, ADA, GivenTo::Nobody);
    let left = forms.app.search_entries(None, 100).expect("a batch");
    let ids: Vec<&str> = left.entries.iter().map(|entry| entry.id.as_str()).collect();
    assert!(!ids.contains(&format!("form-{alone}").as_str()));
    assert!(ids.contains(&format!("form-{shared}").as_str()));
    forms.cleo();
    answer(&mut forms, shared, true);
}

#[test]
fn a_request_goes_on_when_somebody_who_decides_leaves() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    finished(&forms.put(&choose, json!({"id": "person-3", "on": true})));
    invite(&mut forms, form, "person-2");
    forms.ben();
    answer(&mut forms, form, true);
    leave(&mut forms, "3", GivenTo::Nobody);
    forms.ada();
    let waiting = forms.props("/for-me");
    let code = waiting["decide"][0]["code"]
        .as_str()
        .expect("the maker decides");
    finished(&forms.post(&format!("/a/{code}/say"), json!({"word": "yes", "rev": 1})));
}

#[test]
fn who_left_is_no_longer_in_the_list_of_a_form_without_names() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({"names": false, "once": true}));
    invite(&mut forms, form, "person-2");
    forms.ben();
    answer(&mut forms, form, false);
    leave(&mut forms, "2", GivenTo::Nobody);
    let found: Option<(String,)> = forms
        .app
        .run(|| acloud::db::statement(r#"SELECT "people"::text FROM "crowd""#).one())
        .expect("a crowd");
    assert_eq!(found.map(|row| row.0), Some("[]".to_owned()));
    forms.ada();
    assert_eq!(forms.props(&format!("/forms/{form}/answers"))["hidden"], 1);
}

fn left(forms: &mut Forms) -> Vec<(String, String)> {
    let held = forms.app.stand_ins();
    let mut left: Vec<_> = held
        .left()
        .iter()
        .map(|one| (one.kind.clone(), one.name.clone()))
        .collect();
    left.sort();
    left
}

#[test]
fn a_form_only_others_fill_in_keeps_its_answers_for_the_administrators() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    invite(&mut forms, form, "person-3");
    forms.cleo();
    answer(&mut forms, form, true);
    leave(&mut forms, ADA, GivenTo::Nobody);
    let expected = [
        ("form", "Harbour trip"),
        ("office", "Harbour trip (approval)"),
        ("results", "Harbour trip (answers)"),
    ];
    let expected = expected.map(|(kind, name)| (kind.to_owned(), name.to_owned()));
    assert_eq!(left(&mut forms), expected);
    for kind in ["form", "office", "results"] {
        let given = forms.app.hand_over_left(kind, form, "2");
        given.expect("handed over");
    }
    assert!(left(&mut forms).is_empty());
    forms.ben();
    let shown = forms.props(&format!("/forms/{form}/answers"));
    assert_eq!(shown["total"], 1);
}

#[test]
fn what_should_go_to_a_folder_waits_and_can_be_deleted() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({}));
    answer(&mut forms, form, true);
    leave(&mut forms, ADA, GivenTo::TeamFolder("5".to_owned()));
    assert_eq!(left(&mut forms).len(), 4);
    let rows = |forms: &mut Forms| -> i64 {
        let count = || acloud::db::statement(r#"SELECT count(*) FROM "answer""#).one();
        let found: Option<(i64,)> = forms.app.run(count).expect("a count");
        found.map_or(0, |row| row.0)
    };
    assert_eq!(rows(&mut forms), 1);
    for kind in ["form", "results", "sheet", "office"] {
        let gone = forms.app.delete_left(kind, form);
        gone.expect("deleted");
    }
    assert_eq!(rows(&mut forms), 0);
}

#[test]
fn a_maker_hears_when_nobody_can_decide_any_more() {
    let mut forms = Forms::start();
    let form = open(&mut forms, json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    finished(&forms.put(&choose, json!({"id": "person-3", "on": true})));
    answer(&mut forms, form, true);
    leave(&mut forms, "3", GivenTo::Nobody);
    let told: Vec<(Vec<String>, String)> = {
        let held = forms.app.stand_ins();
        let sent = held.notifications.iter();
        sent.map(|(to, one)| (to.clone(), one.kind.clone()))
            .collect()
    };
    let expected = [("3", "request"), ("1", "undecided")];
    let expected = expected.map(|(to, kind)| (vec![to.to_owned()], kind.to_owned()));
    assert_eq!(told, expected, "the own request is not handed to the owner");
    forms.ada();
    assert_eq!(forms.props("/for-me")["decide"], json!([]));
    let settings = forms.props(&format!("/forms/{form}/settings"));
    assert_eq!(settings["undecided"], true);
}

#[test]
fn a_request_agreed_by_one_waits_when_the_other_leaves() {
    let mut forms = Forms::start();
    forms.app.stand_ins().add_person("4", "Dara Finch");
    let form = open(&mut forms, json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    for person in ["person-1", "person-3"] {
        finished(&forms.put(&choose, json!({"id": person, "on": true})));
    }
    invite(&mut forms, form, "person-2");
    forms.ben();
    answer(&mut forms, form, true);
    forms.ada();
    let waiting = forms.props("/for-me");
    let code = waiting["decide"][0]["code"].as_str().expect("a request");
    let path = format!("/a/{code}");
    let yes = json!({"word": "yes", "rev": 1});
    finished(&forms.post(&format!("{path}/say"), yes.clone()));
    leave(&mut forms, "3", GivenTo::Nobody);
    let told: Vec<String> = {
        let held = forms.app.stand_ins();
        let sent = held.notifications.iter();
        sent.filter(|(to, _)| to == &["1"])
            .map(|(_, one)| one.kind.clone())
            .collect()
    };
    assert_eq!(told, ["undecided"]);
    forms.ada();
    assert_eq!(forms.props(&path)["state"], "waiting");
    finished(&forms.put(&choose, json!({"id": "person-4", "on": true})));
    forms.app.sign_in("4", "Dara Finch");
    finished(&forms.post(&format!("{path}/say"), yes));
    assert_eq!(forms.props(&path)["state"], "yes");
}
