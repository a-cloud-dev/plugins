use std::thread;

use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, finished, is_refused, said};

fn open_form(forms: &mut Forms, items: Value, rules: &Value) -> i64 {
    let form = forms.form_of(items);
    finished(&forms.put(&format!("/forms/{form}/rules"), rules.clone()));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": true})));
    form
}

fn name() -> Value {
    json!([{"id": "a", "kind": "short", "title": "Name?", "needed": true, "right": ["Ada"]}])
}

fn sent(text: &str, names: bool) -> Value {
    json!({"values": {"a": {"text": text}}, "names": names})
}

fn count(forms: &mut Forms) -> i64 {
    let count = || statement(r#"SELECT count(*) FROM "answer""#).one::<(i64,)>();
    forms.app.run(count).expect("a count").expect("a row").0
}

#[test]
fn an_answer_is_checked_and_kept() {
    let mut forms = Forms::start();
    let form = open_form(&mut forms, name(), &json!({}));
    let path = format!("/f/{form}");
    forms.ben();
    assert!(is_refused(&forms.post(&path, sent(" ", true))));
    assert_eq!(count(&mut forms), 0);
    said(&forms.post(&path, sent("Ben", true)));
    assert_eq!(count(&mut forms), 1);
}

#[test]
fn who_was_not_asked_does_not_learn_that_there_is_a_form() {
    let mut forms = Forms::start();
    let form = forms.form_of(name());
    let path = format!("/f/{form}");
    assert_eq!(forms.get(&path), Answer::NotFound, "a draft");
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    said(&forms.put(
        &format!("/forms/{form}/people"),
        json!({"id": "person-2", "role": "fill"}),
    ));
    forms.cleo();
    assert_eq!(forms.get(&path), Answer::NotFound);
    assert_eq!(forms.post(&path, sent("Cleo", true)), Answer::NotFound);
    assert_eq!(forms.get("/f/999"), Answer::NotFound);
    forms.ben();
    assert!(matches!(forms.get(&path), Answer::Page(_)));
    assert_eq!(forms.get(&format!("/forms/{form}")), Answer::NotFound);
    assert_eq!(
        forms.get(&format!("/forms/{form}/people")),
        Answer::NotFound
    );
}

#[test]
fn the_right_answers_are_not_sent_to_who_fills_in() {
    let mut forms = Forms::start();
    let form = open_form(&mut forms, name(), &json!({"quiz": true}));
    forms.ben();
    let items = &forms.props(&format!("/f/{form}"))["items"];
    assert_eq!(items[0]["right"], json!([]));
}

#[test]
fn without_names_nothing_leads_to_a_person() {
    let mut forms = Forms::start();
    let rules = json!({"names": false, "once": true});
    let form = open_form(&mut forms, name(), &rules);
    let path = format!("/f/{form}");
    forms.ben();
    said(&forms.post(&path, sent("tea", false)));
    let row = || {
        statement(r#"SELECT "person", "sent_at"::text, "given"::text FROM "answer""#).one::<(
            Option<String>,
            Option<String>,
            String,
        )>()
    };
    let (person, at, given) = forms.app.run(row).expect("a row").expect("an answer");
    assert_eq!((person, at), (None, None));
    assert!(!given.contains("Ben"));
    assert!(is_refused(&forms.post(&path, sent("again", false))));
    assert_eq!(forms.props(&path)["answered"], json!(true));
}

#[test]
fn a_file_without_names_loses_its_name() {
    let mut forms = Forms::start();
    let items = json!([{"id": "f", "kind": "file", "title": "Your plan"}]);
    let form = open_form(&mut forms, items, &json!({"names": false}));
    forms.ben();
    let blob = forms
        .app
        .stand_ins()
        .attach("plan-of-ben-cole.pdf", "application/pdf", b"made up");
    let file = json!({"id": blob.id, "name": "plan-of-ben-cole.pdf", "size": 7});
    let answer = json!({"values": {"f": {"files": [file]}}, "names": false});
    said(&forms.post(&format!("/f/{form}"), answer));
    let row = || {
        statement(
            r#"SELECT "name", "given"::text FROM "answer_file"
               JOIN "answer" ON "answer"."id" = "answer_file"."answer""#,
        )
        .one::<(String, String)>()
    };
    let (name, given) = forms.app.run(row).expect("a row").expect("a file");
    assert_eq!(name, "1.pdf");
    assert!(!given.contains("ben-cole"));
}

#[test]
fn a_change_of_names_is_told_before_anything_is_kept() {
    let mut forms = Forms::start();
    let form = open_form(&mut forms, name(), &json!({"names": true}));
    let rules = format!("/forms/{form}/rules");
    forms.ben();
    assert!(is_refused(
        &forms.post(&format!("/f/{form}"), sent("Ben", false))
    ));
    said(&forms.post(&format!("/f/{form}"), sent("Ben", true)));
    forms.ada();
    assert!(is_refused(&forms.put(&rules, json!({"names": false}))));
    finished(&forms.put(&rules, json!({"names": true, "thanks": "See you"})));
}

#[test]
fn a_form_opens_and_closes_by_the_clock() {
    let mut forms = Forms::start();
    let early = open_form(&mut forms, name(), &json!({"from": "2999-01-01T00:00:00Z"}));
    let late = open_form(
        &mut forms,
        name(),
        &json!({"until": "2020-01-01T00:00:00Z"}),
    );
    for (form, door) in [(early, "early"), (late, "closed")] {
        let shown = forms.props(&format!("/f/{form}"));
        assert_eq!(shown["door"], json!(door));
        assert_eq!(shown["items"], json!([]));
        assert!(is_refused(
            &forms.post(&format!("/f/{form}"), sent("Ada", true))
        ));
    }
}

#[test]
fn answers_to_what_was_not_shown_are_dropped() {
    let mut forms = Forms::start();
    let items = json!([
        {"id": "a", "kind": "one", "title": "Tea?", "options": [{"id": "y"}, {"id": "n"}]},
        {"id": "b", "kind": "short", "title": "Which?", "needed": true, "when": {"item": "a", "any": ["y"]}}
    ]);
    let form = open_form(&mut forms, items, &json!({}));
    let answer = json!({"values": {"a": {"picks": ["n"]}, "b": {"text": "secret"}}, "names": true});
    said(&forms.post(&format!("/f/{form}"), answer));
    let row = || statement(r#"SELECT "given"::text FROM "answer""#).one::<(String,)>();
    let given = forms.app.run(row).expect("a row").expect("an answer").0;
    assert!(!given.contains("secret"));
}

fn at_once(forms: &Forms, form: i64, answer: &Value) -> Vec<bool> {
    let writers = [(); 4].map(|()| {
        let (session, answer) = (forms.app.session(), answer.clone());
        thread::spawn(move || {
            let app = session.open().expect("a second session");
            let mut other = Forms { app };
            matches!(other.post(&format!("/f/{form}"), answer), Answer::Data(_))
        })
    });
    writers.map(|one| one.join().expect("it answers")).to_vec()
}

#[test]
fn the_last_place_goes_to_one_of_those_who_press_at_once() {
    let mut forms = Forms::start();
    let boat = json!([{"id": "a", "kind": "one", "title": "Boat", "options": [{"id": "x", "text": "Nine", "places": 1}]}]);
    let place = open_form(&mut forms, boat, &json!({}));
    let answer = json!({"values": {"a": {"picks": ["x"]}}, "names": true});
    let taken = at_once(&forms, place, &answer);
    assert_eq!(taken.iter().filter(|one| **one).count(), 1);
    assert_eq!(forms.props(&format!("/f/{place}"))["left"]["a.x"], json!(0));

    let most = open_form(&mut forms, name(), &json!({"most": 1}));
    let taken = at_once(&forms, most, &sent("Ada", true));
    assert_eq!(taken.iter().filter(|one| **one).count(), 1);

    let once = open_form(&mut forms, name(), &json!({"once": true, "names": false}));
    let taken = at_once(&forms, once, &sent("Ada", false));
    assert_eq!(taken.iter().filter(|one| **one).count(), 1);
}

#[test]
fn rights_are_given_and_taken_one_by_one() {
    let mut forms = Forms::start();
    let form = forms.form_of(name());
    let people = format!("/forms/{form}/people");
    let give = |role: Value| json!({"id": "person-2", "role": role, "team": true});
    for (role, edits, sees) in [
        ("view", false, false),
        ("answers", false, true),
        ("edit", true, false),
        ("both", true, true),
    ] {
        let shared = said(&forms.ada().put(&people, give(json!(role))));
        assert_eq!(shared["team"][0]["role"], json!(role));
        let frame = forms.ben().props(&format!("/forms/{form}"))["frame"].clone();
        assert_eq!(frame["edit"], json!(edits), "{role}");
        assert_eq!(frame["answers"], json!(sees), "{role}");
        assert_eq!(forms.put(&people, give(json!("both"))), Answer::Denied);
    }
    said(&forms.ada().put(&people, give(Value::Null)));
    assert_eq!(forms.ben().get(&format!("/forms/{form}")), Answer::NotFound);
}
