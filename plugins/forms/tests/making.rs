use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, PICTURE, finished, is_refused, opened, said};

fn question(id: &str, title: &str) -> Value {
    json!({"id": id, "kind": "short", "title": title})
}

#[test]
fn a_new_form_has_one_question_and_belongs_to_its_maker() {
    let mut forms = Forms::start();
    let form = forms.blank();
    let shown = forms.props(&format!("/forms/{form}"));
    assert_eq!(shown["sheets"]["items"][0]["kind"], "one");
    assert_eq!(shown["frame"]["state"], "draft");
    assert_eq!(shown["frame"]["owner"], true);
}

#[test]
fn templates_speak_the_language_of_the_person() {
    let mut forms = Forms::start();
    forms.from("registration");
    forms.app.set_language("de");
    for starter in ["feedback", "registration", "order", "request", "quiz"] {
        let form = forms.from(starter);
        let shown = forms.props(&format!("/forms/{form}"));
        let items = shown["sheets"]["items"].as_array().expect("a list");
        assert!(items.len() >= 3, "{starter} has questions");
        let all_named = items.iter().all(|item| item["title"] != "");
        assert!(all_named, "{starter} has words for every question");
    }
    let titles = forms.titles("/");
    assert!(titles.contains(&"Registration".to_owned()));
    assert!(titles.contains(&"Anmeldung".to_owned()));
}

#[test]
fn whoever_was_not_let_in_finds_nothing() {
    let mut forms = Forms::start();
    let form = forms.form_of(json!([question("a", "Secret plan?")]));
    let missing = form + 1000;
    forms.ben();
    assert_eq!(forms.titles("/"), Vec::<String>::new());
    assert_eq!(forms.props("/")["total"], 0);
    for id in [form, missing] {
        assert_eq!(forms.get(&format!("/forms/{id}")), Answer::NotFound);
        assert_eq!(
            forms.put(&format!("/forms/{id}/paper"), json!({})),
            Answer::NotFound
        );
        assert_eq!(
            forms.put(&format!("/forms/{id}/state"), json!({"state": "open"})),
            Answer::NotFound
        );
        assert_eq!(
            forms.post(&format!("/forms/{id}/copy"), json!({})),
            Answer::NotFound
        );
        assert_eq!(
            forms.post(&format!("/forms/{id}/pictures"), json!({})),
            Answer::NotFound
        );
        assert_eq!(
            forms.post(&format!("/forms/{id}/back"), json!({})),
            Answer::NotFound
        );
        assert_eq!(forms.delete(&format!("/forms/{id}")), Answer::NotFound);
        assert_eq!(forms.delete(&format!("/bin/{id}")), Answer::NotFound);
    }
}

#[test]
fn a_copy_is_a_form_of_its_own() {
    let mut forms = Forms::start();
    let form = forms.form_of(json!([question("a", "Name?")]));
    let copy = opened(&forms.post(&format!("/forms/{form}/copy"), json!({})));
    forms.write(copy, json!({"put": [question("a", "Surname?")]}));
    let first = forms.props(&format!("/forms/{form}"));
    let second = forms.props(&format!("/forms/{copy}"));
    assert_eq!(first["sheets"]["items"][0]["title"], "Name?");
    assert_eq!(second["sheets"]["items"][0]["title"], "Surname?");
    assert_eq!(second["frame"]["title"], "Copy of Harbour day");
}

#[test]
fn a_deleted_form_waits_in_the_bin() {
    let mut forms = Forms::start();
    let form = forms.form_of(json!([question("a", "Name?")]));
    assert!(is_refused(&forms.delete(&format!("/bin/{form}"))));
    assert_eq!(forms.delete(&format!("/forms/{form}")), Answer::Done);
    assert_eq!(forms.get(&format!("/forms/{form}")), Answer::NotFound);
    assert!(forms.titles("/").is_empty());
    assert_eq!(forms.titles("/?part=bin"), ["Harbour day"]);
    assert_eq!(
        forms.post(&format!("/forms/{form}/back"), json!({})),
        Answer::Done
    );
    assert_eq!(forms.titles("/"), ["Harbour day"]);
    forms.delete(&format!("/forms/{form}"));
    assert_eq!(forms.delete(&format!("/bin/{form}")), Answer::Done);
    assert!(forms.titles("/?part=bin").is_empty());
}

#[test]
fn forms_are_found_by_their_name() {
    let mut forms = Forms::start();
    forms.from("order");
    forms.from("quiz");
    assert_eq!(forms.titles("/?q=ORD"), ["Order"]);
    assert_eq!(forms.titles("/?q=%25"), Vec::<String>::new());
}

#[test]
fn what_does_not_fit_is_refused_and_changes_nothing() {
    let mut forms = Forms::start();
    let form = forms.form_of(json!([question("a", "Name?")]));
    let path = format!("/forms/{form}/paper");
    let long = "x".repeat(501);
    let many: Vec<Value> = (0..201)
        .map(|at| question(&format!("i{at}"), "?"))
        .collect();
    let order: Vec<String> = (0..201).map(|at| format!("i{at}")).collect();
    let options: Vec<Value> = (0..101)
        .map(|at| json!({"id": format!("o{at}"), "text": "x"}))
        .collect();
    let refused = [
        json!({"put": [question("a", &long)]}),
        json!({"put": many, "order": order}),
        json!({"put": [{"id": "a", "kind": "one", "options": options}]}),
        json!({"put": [{"id": "a", "kind": "one", "options": [{"id": "x"}, {"id": "x"}]}]}),
        json!({"put": [question("<b>", "?")], "order": ["<b>"]}),
        json!({"put": [{"id": "a", "kind": "scale", "low": 0, "high": 4_000_000}]}),
        json!({"head": {"title": "x".repeat(201)}}),
        json!({"head": {"colour": "red;"}}),
        json!({"put": [{"id": "a", "kind": "script"}]}),
    ];
    for change in refused {
        assert!(is_refused(&forms.put(&path, change.clone())), "{change}");
    }
    assert_eq!(forms.items(form), ["a"]);
}

#[test]
fn a_picture_belongs_to_one_form() {
    let mut forms = Forms::start();
    let form = forms.form_of(json!([question("a", "Name?")]));
    let other = forms.blank();
    let blob = forms
        .app
        .stand_ins()
        .attach("quay.png", "image/png", PICTURE);
    let picture =
        said(&forms.post(&format!("/forms/{form}/pictures"), json!({})))["picture"].clone();
    let item =
        json!({"put": [{"id": "p", "kind": "picture", "picture": picture}], "order": ["a", "p"]});
    assert_eq!(
        forms.put(&format!("/forms/{other}/paper"), item.clone()),
        Answer::NotFound
    );
    forms.write(form, item);
    let Answer::Page(screen) = forms.get(&format!("/forms/{form}")) else {
        panic!("the form opens");
    };
    assert_eq!(screen.files[0].key, format!("picture-{picture}"));

    let copy = opened(&forms.post(&format!("/forms/{form}/copy"), json!({})));
    forms.delete(&format!("/forms/{form}"));
    forms.delete(&format!("/bin/{form}"));
    assert!(
        forms.app.stand_ins().blob(&blob.id).is_some(),
        "the copy still shows it"
    );
    forms.delete(&format!("/forms/{copy}"));
    forms.delete(&format!("/bin/{copy}"));
    assert!(
        !forms
            .app
            .stand_ins()
            .blob(&blob.id)
            .is_some_and(|(_, kept)| kept)
    );
}

#[test]
fn only_pictures_are_taken_as_pictures() {
    let mut forms = Forms::start();
    let form = forms.blank();
    let path = format!("/forms/{form}/pictures");
    assert!(is_refused(&forms.post(&path, json!({}))));
    forms
        .app
        .stand_ins()
        .attach("page.svg", "image/svg+xml", b"<svg/>");
    assert!(is_refused(&forms.post(&path, json!({}))));
}

#[test]
fn a_form_opens_with_a_question_and_never_becomes_a_draft_again() {
    let mut forms = Forms::start();
    let form = forms.form_of(json!([{"id": "t", "kind": "text", "title": "Hello"}]));
    let path = format!("/forms/{form}/state");
    assert!(is_refused(&forms.put(&path, json!({"state": "open"}))));
    forms.write(
        form,
        json!({"put": [question("a", "Name?")], "order": ["t", "a"]}),
    );
    finished(&forms.put(&path, json!({"state": "open"})));
    assert!(is_refused(&forms.put(&path, json!({"state": "draft"}))));
    finished(&forms.put(&path, json!({"state": "closed"})));
    assert!(is_refused(&forms.put(&path, json!({"state": "gone"}))));
}

#[test]
fn a_logo_of_another_form_is_not_found() {
    let mut forms = Forms::start();
    let form = forms.blank();
    let other = forms.blank();
    forms
        .app
        .stand_ins()
        .attach("logo.png", "image/png", PICTURE);
    let logo = said(&forms.post(&format!("/forms/{form}/pictures"), json!({})))["picture"].clone();
    let head = json!({"head": {"title": "Quay", "position": 50, "logo": logo}});
    assert_eq!(
        forms.put(&format!("/forms/{other}/paper"), head.clone()),
        Answer::NotFound
    );
    said(&forms.put(&format!("/forms/{form}/paper"), head));
}

#[test]
fn the_names_the_app_uses_itself_are_no_ids() {
    let mut forms = Forms::start();
    let form = forms.blank();
    let path = format!("/forms/{form}/paper");
    let end = json!({"put": [question("end", "Name?")], "order": ["end"]});
    assert!(is_refused(&forms.put(&path, end)));
    let other = json!({"id": "a", "kind": "one", "options": [{"id": "other", "text": "Tea"}]});
    assert!(is_refused(
        &forms.put(&path, json!({"put": [other], "order": ["a"]}))
    ));
}

#[test]
fn a_ready_design_becomes_the_picture_on_top() {
    let mut forms = Forms::start();
    let form = forms.from("registration");
    let shown = forms.props(&format!("/forms/{form}"));
    assert!(shown["sheets"]["head"]["picture"].is_number(), "{shown}");
    let path = format!("/forms/{form}/design");
    let added = said(&forms.post(&path, json!({"design": "dusk"})));
    assert!(added["picture"].is_number());
    assert_eq!(
        forms.post(&path, json!({"design": "none"})),
        Answer::NotFound
    );
    forms.ben();
    assert_eq!(
        forms.post(&path, json!({"design": "dusk"})),
        Answer::NotFound
    );
}

#[test]
fn a_question_without_choices_neither_opens_nor_blocks_a_form() {
    let mut forms = Forms::start();
    let empty = json!({"id": "a", "kind": "one", "title": "Which?", "needed": true});
    let form = forms.form_of(json!([empty, question("b", "Name?")]));
    let state = format!("/forms/{form}/state");
    assert!(is_refused(&forms.put(&state, json!({"state": "open"}))));
    let paper = format!("/forms/{form}/paper");
    let away = json!({"gone": ["a"], "order": ["b"]});
    said(&forms.put(&paper, away));
    finished(&forms.put(&state, json!({"state": "open"})));
    said(&forms.put(&paper, json!({"put": [empty], "order": ["a", "b"]})));
    let sent = json!({"names": true, "values": {"b": {"text": "Lea"}}});
    said(&forms.post(&format!("/f/{form}"), sent));
}
