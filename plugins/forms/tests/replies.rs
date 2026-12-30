use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, finished, is_refused, said};
use crate::results::exported;

fn open(forms: &mut Forms, items: Value, rules: Value) -> i64 {
    let form = forms.form_of(items);
    finished(&forms.put(&format!("/forms/{form}/rules"), rules));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": true})));
    form
}

fn days() -> Value {
    json!([
        {"id": "d", "kind": "one", "title": "Day?", "points": 2, "right": ["x"], "praise": "Well done", "correction": "It was Friday",
         "options": [{"id": "x", "text": "Friday", "places": 1}, {"id": "y", "text": "Sunday"}]},
        {"id": "w", "kind": "long", "title": "Why?", "points": 3}
    ])
}

fn sent(day: &str, code: Option<&Value>) -> Value {
    json!({"names": true, "code": code, "values": {"d": {"picks": [day]}, "w": {"text": "Because"}}})
}

fn send(forms: &mut Forms, form: i64, day: &str) -> Value {
    said(&forms.post(&format!("/f/{form}"), sent(day, None)))
}

fn heard(forms: &mut Forms, person: &str) -> Vec<String> {
    let held = forms.app.stand_ins();
    let sent = held.notifications.iter();
    sent.filter(|(to, _)| to.iter().any(|one| one == person))
        .map(|(_, one)| one.kind.clone())
        .collect()
}

#[test]
fn ones_own_answer_can_be_changed_and_keeps_its_place() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"change": true, "once": true}));
    let path = format!("/f/{form}");
    forms.ben();
    let code = send(&mut forms, form, "x")["code"].clone();
    let change = format!("{path}?change={}", code.as_str().expect("a code"));
    let shown = forms.props(&change);
    assert_eq!(shown["start"]["d"]["picks"], json!(["x"]));
    assert_eq!(
        shown["full"],
        json!([]),
        "the own place is free for oneself"
    );
    said(&forms.post(&path, sent("x", Some(&code))));
    said(&forms.post(&path, sent("y", Some(&code))));
    forms.cleo();
    assert_eq!(forms.get(&change), Answer::NotFound);
    assert_eq!(forms.post(&path, sent("x", Some(&code))), Answer::NotFound);
    send(&mut forms, form, "x");
    forms.ada();
    assert_eq!(forms.props(&format!("/forms/{form}/answers"))["total"], 2);
}

#[test]
fn an_answer_stays_when_changing_is_not_allowed() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({}));
    forms.ben();
    let code = send(&mut forms, form, "y")["code"].clone();
    assert!(is_refused(
        &forms.post(&format!("/f/{form}"), sent("x", Some(&code)))
    ));
}

#[test]
fn a_quiz_counts_points_and_the_maker_adds_the_rest() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"quiz": true}));
    forms.ben();
    let wrong = send(&mut forms, form, "y");
    assert_eq!(wrong["marks"]["got"], 0);
    assert_eq!(wrong["marks"]["waiting"], 1);
    assert_eq!(wrong["marks"]["marks"][0]["rights"], json!(["Friday"]));
    assert_eq!(wrong["marks"]["marks"][0]["words"], "It was Friday");
    let right = send(&mut forms, form, "x");
    assert_eq!(
        (&right["marks"]["got"], &right["marks"]["of"]),
        (&json!(2), &json!(5))
    );
    let path = format!("/a/{}", right["code"].as_str().expect("a code"));
    let points = json!({"item": "w", "points": 3});
    assert_eq!(
        forms.put(&format!("{path}/points"), points.clone()),
        Answer::Denied
    );
    forms.ada();
    let many = json!({"item": "w", "points": 4});
    assert!(is_refused(&forms.put(&format!("{path}/points"), many)));
    finished(&forms.put(&format!("{path}/points"), points));
    forms.ben();
    assert_eq!(forms.props(&path)["marks"]["got"], 5);
    forms.cleo();
    assert_eq!(forms.get(&path), Answer::NotFound);
}

#[test]
fn marks_wait_until_the_maker_shows_them() {
    let mut forms = Forms::start();
    let rules = json!({"quiz": true, "marks_now": false});
    let form = open(&mut forms, days(), rules);
    forms.ben();
    let answer = send(&mut forms, form, "y");
    assert_eq!(answer["marks"], Value::Null);
    let path = format!("/a/{}", answer["code"].as_str().expect("a code"));
    assert_eq!(forms.props(&path)["marks"], Value::Null);
    forms.ada();
    assert_eq!(forms.props(&path)["marks"]["got"], 0);
}

#[test]
fn a_request_needs_the_yes_of_everyone_named() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    for person in ["person-1", "person-3"] {
        finished(&forms.put(&choose, json!({"id": person, "on": true})));
    }
    forms.ben();
    let code = send(&mut forms, form, "y")["code"].clone();
    let path = format!("/a/{}", code.as_str().expect("a code"));
    let say = format!("{path}/say");
    assert!(
        is_refused(&forms.post(&say, json!({"word": "yes"}))),
        "not one's own"
    );
    forms.cleo();
    assert_eq!(forms.props("/for-me")["decide"][0]["name"], "Ben Cole");
    assert!(
        is_refused(&forms.post(&say, json!({"word": "ask"}))),
        "a question has words"
    );
    finished(&forms.post(
        &say,
        json!({"word": "ask", "words": "For how long?", "rev": 1}),
    ));
    forms.ben();
    finished(&forms.post(&say, json!({"word": "reply", "words": "Two days"})));
    forms.cleo();
    finished(&forms.post(&say, json!({"word": "yes", "rev": 2})));
    assert_eq!(forms.props(&path)["state"], "waiting");
    forms.ada();
    finished(&forms.post(&say, json!({"word": "yes", "rev": 2})));
    assert!(is_refused(&forms.post(&say, json!({"word": "no"}))));
    forms.ben();
    let shown = forms.props(&path);
    assert_eq!(shown["state"], "yes");
    assert_eq!(shown["steps"].as_array().map(Vec::len), Some(4));
    assert_eq!(heard(&mut forms, "2"), ["asked", "agreed"]);
    assert_eq!(heard(&mut forms, "3"), ["request", "replied"]);
}

#[test]
fn who_decides_sees_the_request_and_not_the_other_answers() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    finished(&forms.put(&choose, json!({"id": "person-3", "on": true})));
    forms.ben();
    let code = send(&mut forms, form, "y")["code"].clone();
    forms.cleo();
    let shown = forms.props(&format!("/a/{}", code.as_str().expect("a code")));
    assert_eq!(
        (&shown["decides"], &shown["maker"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(
        forms.get(&format!("/forms/{form}/answers")),
        Answer::NotFound
    );
}

fn request(forms: &mut Forms, people: &[&str]) -> (String, String) {
    forms.app.stand_ins().add_person("4", "Dara Finch");
    let form = open(forms, days(), json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    for person in people {
        finished(&forms.put(&choose, json!({"id": person, "on": true})));
    }
    forms.ben();
    let code = send(forms, form, "y")["code"].clone();
    forms.ada();
    let path = format!("/a/{}", code.as_str().expect("a code"));
    (choose, path)
}

fn agree(forms: &mut Forms, path: &str) {
    let yes = json!({"word": "yes", "rev": 1});
    finished(&forms.post(&format!("{path}/say"), yes));
}

#[test]
fn taking_somebody_off_never_agrees_and_who_is_named_next_is_asked() {
    let mut forms = Forms::start();
    let (choose, path) = request(&mut forms, &["person-1", "person-3"]);
    agree(&mut forms, &path);
    finished(&forms.put(&choose, json!({"id": "person-3", "on": false})));
    assert_eq!(forms.props(&path)["state"], "waiting");
    assert!(heard(&mut forms, "2").is_empty());
    finished(&forms.put(&choose, json!({"id": "person-4", "on": true})));
    assert_eq!(heard(&mut forms, "4"), ["request"]);
    assert_eq!(heard(&mut forms, "1"), ["request"], "not asked again");
    forms.app.sign_in("4", "Dara Finch");
    agree(&mut forms, &path);
    assert_eq!(forms.props(&path)["state"], "yes");
}

#[test]
fn who_was_named_meanwhile_is_asked_when_the_last_open_one_goes() {
    let mut forms = Forms::start();
    let (choose, path) = request(&mut forms, &["person-1", "person-3"]);
    finished(&forms.put(&choose, json!({"id": "person-4", "on": true})));
    agree(&mut forms, &path);
    finished(&forms.put(&choose, json!({"id": "person-3", "on": false})));
    assert_eq!(forms.props(&path)["state"], "waiting");
    assert_eq!(heard(&mut forms, "4"), ["request"]);
}

#[test]
fn a_yes_that_goes_does_not_agree_for_those_who_stay() {
    let mut forms = Forms::start();
    let (choose, path) = request(&mut forms, &["person-1", "person-3", "person-4"]);
    agree(&mut forms, &path);
    forms.cleo();
    agree(&mut forms, &path);
    forms.ada();
    for person in ["person-4", "person-3"] {
        finished(&forms.put(&choose, json!({"id": person, "on": false})));
        assert_eq!(forms.props(&path)["state"], "waiting");
    }
}

#[test]
fn a_request_nobody_is_left_for_goes_to_the_owner() {
    let mut forms = Forms::start();
    let (choose, path) = request(&mut forms, &["person-3"]);
    finished(&forms.put(&choose, json!({"id": "person-3", "on": false})));
    assert_eq!(heard(&mut forms, "1"), ["request"]);
    agree(&mut forms, &path);
    assert_eq!(forms.props(&path)["state"], "yes");
}

#[test]
fn what_is_to_fill_in_is_listed_until_it_is_done() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"names": false, "once": true}));
    forms.ben();
    assert_eq!(forms.props("/for-me")["fill"][0]["id"], form);
    let answer = json!({"names": false, "values": {"d": {"picks": ["y"]}}});
    said(&forms.post(&format!("/f/{form}"), answer));
    let shown = forms.props("/for-me");
    assert_eq!((&shown["fill"], &shown["sent"]), (&json!([]), &json!([])));
}

#[test]
fn a_link_fills_in_known_questions_only() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({}));
    let shown = forms.props(&format!("/f/{form}?d=Sunday&nothing=1"));
    assert_eq!(shown["given"], json!({"d": "Sunday"}));
}

#[test]
fn a_reminder_goes_to_those_who_have_not_answered() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({}));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": false})));
    for person in ["person-2", "person-3"] {
        let given = json!({"id": person, "role": "fill"});
        said(&forms.put(&format!("/forms/{form}/people"), given));
    }
    forms.ben();
    send(&mut forms, form, "y");
    let path = format!("/forms/{form}/remind");
    assert_eq!(forms.post(&path, json!({})), Answer::NotFound);
    forms.ada();
    let turnout = &forms.props(&format!("/forms/{form}/settings"))["turnout"];
    assert_eq!(turnout, &json!({"answered": 1, "asked": 2, "unread": []}));
    assert_eq!(said(&forms.post(&path, json!({})))["told"], 1);
    assert_eq!(heard(&mut forms, "3"), ["reminder"]);
    assert!(heard(&mut forms, "2").is_empty());
    assert!(is_refused(&forms.post(&path, json!({}))), "once a day");
}

#[test]
fn without_names_the_turnout_is_silent_below_five_and_nobody_is_reminded() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"names": false, "once": true}));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": false})));
    let given = json!({"id": "person-2", "role": "fill"});
    said(&forms.put(&format!("/forms/{form}/people"), given));
    forms.ben();
    let answer = json!({"names": false, "values": {"d": {"picks": ["y"]}}});
    said(&forms.post(&format!("/f/{form}"), answer));
    forms.ada();
    let shown = forms.props(&format!("/forms/{form}/settings"));
    assert_eq!(shown["turnout"], Value::Null);
    assert!(is_refused(
        &forms.post(&format!("/forms/{form}/remind"), json!({}))
    ));
}

#[test]
fn nobody_decides_on_the_own_request_while_others_can() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    for person in ["person-2", "person-3"] {
        finished(&forms.put(&choose, json!({"id": person, "on": true})));
    }
    forms.ben();
    let code = send(&mut forms, form, "y")["code"].clone();
    let path = format!("/a/{}", code.as_str().expect("a code"));
    assert_eq!(forms.props(&path)["decides"], false);
    forms.cleo();
    finished(&forms.post(&format!("{path}/say"), json!({"word": "yes", "rev": 1})));
    assert_eq!(forms.props(&path)["state"], "yes");
}

#[test]
fn the_table_holds_points_and_decisions() {
    let mut forms = Forms::start();
    let form = open(&mut forms, days(), json!({"quiz": true, "approval": true}));
    let choose = format!("/forms/{form}/approvers");
    finished(&forms.put(&choose, json!({"id": "person-3", "on": true})));
    forms.ben();
    send(&mut forms, form, "x");
    forms.ada();
    let text = String::from_utf8(exported(&mut forms, form, "csv").1).expect("text");
    assert!(
        text.contains(r#""Points";"Possible points";"Approval""#),
        "{text}"
    );
    assert!(text.contains(r#";2;5;"Open""#), "{text}");
}
