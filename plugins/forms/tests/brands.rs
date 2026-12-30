use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, PICTURE, finished, is_refused, said};

fn brand(forms: &mut Forms) -> Value {
    let input = json!({"name": "North Quay", "colour": "#1f8a8a", "closing": "North Quay, Pier 4"});
    forms.post("/brands", input);
    forms.props("/brands")["brands"][0]["id"].clone()
}

fn open(forms: &mut Forms) -> i64 {
    let form = forms.form_of(json!([{"id": "a", "kind": "short", "title": "Name?"}]));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": true})));
    form
}

#[test]
fn a_change_of_the_brand_reaches_every_form_that_uses_it() {
    let mut forms = Forms::start();
    let id = brand(&mut forms);
    let made = [open(&mut forms), open(&mut forms)];
    for form in made {
        finished(&forms.put(&format!("/forms/{form}/brand"), json!({"brand": id})));
    }
    forms
        .app
        .stand_ins()
        .attach("logo.png", "image/png", PICTURE);
    forms.put(&format!("/brands/{id}/logo"), json!({}));
    forms.put(
        &format!("/brands/{id}"),
        json!({"name": "South Quay", "colour": "#c2414b"}),
    );
    forms.ben();
    for form in made {
        let Answer::Page(screen) = forms.get(&format!("/f/{form}")) else {
            panic!("the form opens");
        };
        assert!(screen.props.contains("#c2414b"));
        assert_eq!(screen.files[0].key, format!("brand-{id}-logo"));
    }
    assert_eq!(
        forms.props("/brands")["brands"],
        json!([]),
        "only its look is seen"
    );
}

#[test]
fn a_brand_of_somebody_else_is_not_found_until_it_is_shared() {
    let mut forms = Forms::start();
    let id = brand(&mut forms);
    let one = format!("/brands/{id}");
    let input = json!({"name": "Mine now"});
    forms.ben();
    let form = forms.blank();
    let choose = format!("/forms/{form}/brand");
    assert_eq!(forms.put(&choose, json!({"brand": id})), Answer::NotFound);
    assert_eq!(forms.put(&one, input.clone()), Answer::NotFound);
    assert_eq!(forms.delete(&one), Answer::NotFound);
    assert_eq!(forms.get(&format!("{one}/people")), Answer::NotFound);
    forms.ada();
    said(&forms.put(&format!("{one}/wide"), json!({"wide": true})));
    forms.ben();
    finished(&forms.put(&choose, json!({"brand": id})));
    assert_eq!(forms.put(&one, input), Answer::Denied);
    assert_eq!(forms.delete(&one), Answer::Denied);
}

#[test]
fn a_form_stays_when_its_brand_goes() {
    let mut forms = Forms::start();
    let id = brand(&mut forms);
    let form = open(&mut forms);
    finished(&forms.put(&format!("/forms/{form}/brand"), json!({"brand": id})));
    forms.delete(&format!("/brands/{id}"));
    assert_eq!(forms.props(&format!("/f/{form}"))["brand"], Value::Null);
    assert!(is_refused(&forms.post("/brands", json!({"name": " "}))));
    assert!(is_refused(
        &forms.post("/brands", json!({"name": "A", "colour": "red"}))
    ));
}

#[test]
fn only_an_administrator_makes_a_brand_the_standard_of_new_forms() {
    let mut forms = Forms::start();
    let id = brand(&mut forms);
    let path = format!("/brands/{id}/standard");
    assert_eq!(forms.put(&path, json!({"standard": true})), Answer::Denied);
    forms.app.stand_ins().make_administrator("1");
    forms.put(&path, json!({"standard": true}));
    forms.ben();
    let form = forms.blank();
    assert_eq!(forms.props(&format!("/forms/{form}"))["brand"]["id"], id);
    forms.ada();
    said(&forms.put(&format!("/brands/{id}/wide"), json!({"wide": false})));
    forms.ben();
    let form = forms.blank();
    assert_eq!(forms.props(&format!("/forms/{form}"))["brand"], Value::Null);
}

#[test]
fn a_brand_takes_a_picture_from_files_only_from_who_may_change_it() {
    let mut forms = Forms::start();
    let brand = json!({"name": "Harbour club", "colour": "", "closing": ""});
    finished(&forms.post("/brands", brand));
    let id = forms.props("/brands")["brands"][0]["id"].clone();
    let picture = {
        let mut held = forms.app.stand_ins();
        let picture = held.add_file(None, "logo.png", PICTURE);
        held.give_file("1", &picture, false);
        held.give_file("2", &picture, false);
        picture
    };
    let path = format!("/brands/{id}/logo/taken");
    forms.ben();
    assert_eq!(
        forms.post(&path, json!({ "file": picture })),
        Answer::NotFound
    );
    forms.ada();
    finished(&forms.post(&path, json!({ "file": picture })));
    assert_eq!(forms.props("/brands")["brands"][0]["logo"], true);
}
