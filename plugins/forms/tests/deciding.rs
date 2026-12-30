use acloud::serde_json::{Value, json};

use crate::kit::{Forms, finished};
use crate::replies::{days, heard, open, send};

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

fn left(forms: &mut Forms, form: &str) -> (Value, Value) {
    let row = forms.props(&format!("{form}/answers?part=list"))["rows"][0]["left"].clone();
    (
        row,
        forms.props(&format!("{form}/settings"))["left"].clone(),
    )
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
    assert_eq!(heard(&mut forms, "1"), ["request", "undecided"]);
    forms.app.sign_in("4", "Dara Finch");
    agree(&mut forms, &path);
    assert_eq!(forms.props(&path)["state"], "yes");
}

#[test]
fn who_is_named_while_others_still_decide_is_asked_at_once_and_has_to_agree() {
    let mut forms = Forms::start();
    let (choose, path) = request(&mut forms, &["person-1", "person-3"]);
    finished(&forms.put(&choose, json!({"id": "person-4", "on": true})));
    assert_eq!(heard(&mut forms, "4"), ["request"]);
    assert_eq!(
        forms.props(&path)["turns"],
        json!(["Ada Berg", "Cleo Diaz", "Dara Finch"])
    );
    agree(&mut forms, &path);
    forms.cleo();
    agree(&mut forms, &path);
    assert_eq!(forms.props(&path)["state"], "waiting");
    assert_eq!(forms.props(&path)["turns"], json!(["Dara Finch"]));
    forms.app.sign_in("4", "Dara Finch");
    agree(&mut forms, &path);
    assert_eq!(forms.props(&path)["state"], "yes");
    assert_eq!(forms.props(&path)["turns"], json!([]));
}

#[test]
fn the_owner_hears_and_sees_that_nobody_is_left_to_decide() {
    let mut forms = Forms::start();
    let (choose, path) = request(&mut forms, &["person-1", "person-3"]);
    let form = choose.replace("/approvers", "");
    agree(&mut forms, &path);
    assert_eq!(left(&mut forms, &form), (json!(false), json!(0)));
    finished(&forms.put(&choose, json!({"id": "person-3", "on": false})));
    assert_eq!(heard(&mut forms, "1"), ["request", "undecided"]);
    assert_eq!(forms.props(&path)["turns"], json!([]));
    assert_eq!(left(&mut forms, &form), (json!(true), json!(1)));
    finished(&forms.put(&choose, json!({"id": "person-4", "on": true})));
    assert_eq!(left(&mut forms, &form), (json!(false), json!(0)));
    assert_eq!(heard(&mut forms, "1"), ["request", "undecided"]);
}

#[test]
fn an_owner_who_asked_hears_it_too_and_never_decides() {
    let mut forms = Forms::start();
    forms.app.stand_ins().add_person("4", "Dara Finch");
    let form = open(&mut forms, days(), json!({"approval": true}));
    let choose = format!("/forms/{form}/approvers");
    finished(&forms.put(&choose, json!({"id": "person-3", "on": true})));
    let code = send(&mut forms, form, "y")["code"].clone();
    let path = format!("/a/{}", code.as_str().expect("a code"));
    finished(&forms.put(&choose, json!({"id": "person-3", "on": false})));
    assert_eq!(heard(&mut forms, "1"), ["undecided"]);
    let shown = forms.props(&path);
    assert_eq!(
        (&shown["state"], &shown["decides"]),
        (&json!("waiting"), &json!(false))
    );
    finished(&forms.put(&choose, json!({"id": "person-4", "on": true})));
    assert_eq!(heard(&mut forms, "4"), ["request"]);
}

#[test]
fn the_owner_steps_back_when_somebody_is_named_again() {
    let mut forms = Forms::start();
    let (choose, path) = request(&mut forms, &["person-3"]);
    finished(&forms.put(&choose, json!({"id": "person-3", "on": false})));
    assert_eq!(forms.props(&path)["turns"], json!(["Ada Berg"]));
    finished(&forms.put(&choose, json!({"id": "person-4", "on": true})));
    assert_eq!(forms.props(&path)["turns"], json!(["Dara Finch"]));
    assert_eq!(forms.props(&path)["decides"], false);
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
