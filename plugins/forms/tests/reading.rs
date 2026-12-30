use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, finished, is_refused, said};
use crate::results::exported;

pub fn open(forms: &mut Forms, items: Value, rules: Value) -> i64 {
    let form = forms.form_of(items);
    finished(&forms.put(&format!("/forms/{form}/rules"), rules));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": true})));
    form
}

pub fn tea() -> Value {
    json!([{"id": "t", "kind": "short", "title": "Tea?"}])
}

pub fn send(forms: &mut Forms, form: i64, names: bool, values: Value) -> Answer {
    forms.post(
        &format!("/f/{form}"),
        json!({"names": names, "values": values}),
    )
}

fn decides(forms: &mut Forms, form: i64, person: &str, on: bool) {
    let chosen = json!({"id": person, "on": on});
    finished(&forms.put(&format!("/forms/{form}/approvers"), chosen));
}

pub fn attached(forms: &mut Forms, name: &str) -> Value {
    let mut held = forms.app.stand_ins();
    let blob = held.attach(name, "application/pdf", name.as_bytes());
    json!({"id": blob.id, "name": name, "size": blob.size})
}

fn request(forms: &mut Forms, form: i64, text: &str) -> String {
    let sent = said(&send(forms, form, true, json!({"t": {"text": text}})));
    format!("/a/{}", sent["code"].as_str().expect("a code"))
}

fn say(forms: &mut Forms, path: &str, word: &str) -> Answer {
    let rev = forms.props(path)["rev"].clone();
    forms.post(&format!("{path}/say"), json!({"word": word, "rev": rev}))
}

#[test]
fn answers_keep_what_was_said_to_choices_that_are_gone() {
    let mut forms = Forms::start();
    let option = |id: &str, text: &str| json!({"id": id, "text": text});
    let row = |id: &str, text: &str| json!({"id": id, "text": text});
    let items = json!([
        {"id": "d", "kind": "one", "title": "Day?", "options": [option("x", "Friday"), option("y", "Sunday")]},
        {"id": "g", "kind": "grid", "title": "Happy?", "rows": [row("m", "Music"), row("f", "Food")], "options": [option("u", "Yes"), option("n", "No")]}
    ]);
    let form = open(&mut forms, items, json!({}));
    let values = json!({"d": {"picks": ["x"]}, "g": {"lines": {"m": ["u"], "f": ["n"]}}});
    said(&send(&mut forms, form, true, values));
    let put = json!([
        {"id": "d", "kind": "one", "title": "Day?", "options": [option("y", "Sunday")]},
        {"id": "g", "kind": "grid", "title": "Happy?", "rows": [row("f", "Food")], "options": [option("u", "Yes")]}
    ]);
    forms.write(form, json!({ "put": put }));
    let path = format!("/forms/{form}/answers");
    let shown = &forms.props(&format!("{path}?part=list"))["rows"][0]["said"];
    assert_eq!(shown[0]["words"], "Friday");
    assert_eq!(shown[1]["words"], "Food: No; Music: Yes");
    let summary = forms.props(&path)["summary"].clone();
    let bars = json!([{"label": "Sunday", "count": 0}, {"label": "Friday", "count": 1}]);
    assert_eq!(summary[0]["bars"], bars);
    let lanes = json!([{"label": "Yes", "counts": [0, 1]}, {"label": "No", "counts": [1, 0]}]);
    assert_eq!(summary[1]["lanes"], lanes);
    let text = String::from_utf8(exported(&mut forms, form, "csv").1).expect("text");
    assert!(
        text.contains(r#""Friday";"Food: No; Music: Yes""#),
        "{text}"
    );
}

#[test]
fn a_decision_counts_only_for_what_was_read() {
    let mut forms = Forms::start();
    let form = open(&mut forms, tea(), json!({"approval": true, "change": true}));
    decides(&mut forms, form, "person-3", true);
    forms.ben();
    let path = request(&mut forms, form, "One day off");
    forms.cleo();
    let read = forms.props(&path)["rev"].clone();
    forms.ben();
    let code = path.trim_start_matches("/a/").to_owned();
    let changed =
        json!({"names": true, "code": code, "values": {"t": {"text": "Thirty days off"}}});
    said(&forms.post(&format!("/f/{form}"), changed));
    forms.cleo();
    let yes = json!({"word": "yes", "rev": read});
    assert!(is_refused(&forms.post(&format!("{path}/say"), yes)));
    assert_eq!(forms.props(&path)["state"], "waiting");
    finished(&say(&mut forms, &path, "yes"));
    assert_eq!(forms.props(&path)["state"], "yes");
}

#[test]
fn who_no_longer_decides_neither_reads_nor_decides() {
    let mut forms = Forms::start();
    let form = open(&mut forms, tea(), json!({"approval": true}));
    decides(&mut forms, form, "person-1", true);
    decides(&mut forms, form, "person-3", true);
    forms.ben();
    let (one, two) = (
        request(&mut forms, form, "First"),
        request(&mut forms, form, "Second"),
    );
    forms.ada();
    finished(&say(&mut forms, &one, "yes"));
    decides(&mut forms, form, "person-3", false);
    assert_eq!(
        forms.props(&one)["state"],
        "yes",
        "everyone left has agreed"
    );
    assert_eq!(forms.props(&two)["state"], "waiting");
    forms.cleo();
    for path in [&one, &two] {
        assert_eq!(forms.get(path), Answer::NotFound);
        let word = json!({"word": "yes", "rev": 0});
        assert_eq!(forms.post(&format!("{path}/say"), word), Answer::NotFound);
    }
    assert_eq!(forms.props("/for-me")["decide"], json!([]));
}

#[test]
fn nobody_decides_alone_on_the_own_request() {
    let mut forms = Forms::start();
    let form = open(&mut forms, tea(), json!({"approval": true}));
    let settings = format!("/forms/{form}/settings");
    assert_eq!(forms.props(&settings)["undecided"], true);
    let values = json!({"t": {"text": "A day off"}});
    forms.ben();
    assert_eq!(forms.props(&format!("/f/{form}"))["door"], "nobody");
    assert!(is_refused(&send(&mut forms, form, true, values.clone())));
    forms.ada();
    decides(&mut forms, form, "person-2", true);
    assert_eq!(forms.props(&settings)["undecided"], false);
    forms.ben();
    assert!(is_refused(&send(&mut forms, form, true, values.clone())));
    forms.cleo();
    let path = request(&mut forms, form, "A day off");
    forms.ada();
    decides(&mut forms, form, "person-2", false);
    assert_eq!(forms.props(&path)["decides"], true, "the owner takes over");
    decides(&mut forms, form, "person-3", true);
    assert_eq!(forms.props(&path)["decides"], true);
    forms.cleo();
    assert_eq!(forms.props(&path)["decides"], false);
    assert!(is_refused(&say(&mut forms, &path, "yes")));
}

#[test]
fn changing_an_answer_keeps_what_was_said_to_what_is_gone() {
    let mut forms = Forms::start();
    let option = |id: &str, text: &str| json!({"id": id, "text": text});
    let items = json!([
        {"id": "a", "kind": "short", "title": "Name?"},
        {"id": "b", "kind": "file", "title": "Proof"},
        {"id": "c", "kind": "many", "title": "Help?", "options": [option("k", "Kitchen"), option("s", "Stage")]}
    ]);
    let form = open(&mut forms, items, json!({"change": true}));
    forms.ben();
    let file = attached(&mut forms, "proof.pdf");
    let values = json!({"a": {"text": "Ben"}, "b": {"files": [file]}, "c": {"picks": ["k", "s"]}});
    let code = said(&send(&mut forms, form, true, values))["code"].clone();
    forms.ada();
    let put =
        json!([{"id": "c", "kind": "many", "title": "Help?", "options": [option("s", "Stage")]}]);
    forms.write(form, json!({"gone": ["b"], "put": put}));
    forms.ben();
    let path = format!("/f/{form}");
    let start = &forms.props(&format!("{path}?change={}", code.as_str().expect("a code")))["start"];
    assert_eq!(start["c"]["picks"], json!(["s"]));
    let values = json!({"a": {"text": "Ben Cole"}, "c": {"picks": ["s"]}});
    said(&forms.post(
        &path,
        json!({"names": true, "code": code, "values": values}),
    ));
    let shown = forms.props(&format!("/a/{}", code.as_str().expect("a code")))["said"].clone();
    let words: Vec<&str> = shown
        .as_array()
        .expect("answers")
        .iter()
        .filter_map(|one| one["words"].as_str())
        .collect();
    assert_eq!(words, ["Ben Cole", "Stage, Kitchen", "proof.pdf"]);
    assert_eq!(shown[2]["files"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_group_that_cannot_be_read_is_named() {
    let mut forms = Forms::start();
    let form = open(&mut forms, tea(), json!({}));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": false})));
    for who in ["group-20", "person-3"] {
        let given = json!({"id": who, "role": "fill"});
        said(&forms.put(&format!("/forms/{form}/people"), given));
    }
    let turnout = forms.props(&format!("/forms/{form}/settings"))["turnout"].clone();
    let expected = json!({"answered": null, "asked": null, "unread": ["Harbour crew"]});
    assert_eq!(turnout, expected);
    let done = said(&forms.post(&format!("/forms/{form}/remind"), json!({})));
    assert_eq!(done, json!({"told": 1, "unread": ["Harbour crew"]}));
}

#[test]
fn only_a_full_choice_is_told_and_a_refused_request_frees_its_place() {
    let mut forms = Forms::start();
    let items = json!([{"id": "d", "kind": "one", "title": "Boat?", "options": [
        {"id": "x", "text": "Nine", "places": 1}, {"id": "y", "text": "Ten", "places": 7}]}]);
    let form = open(&mut forms, items, json!({"approval": true}));
    decides(&mut forms, form, "person-1", true);
    let path = format!("/f/{form}");
    forms.ben();
    assert_eq!(forms.props(&path)["full"], json!([]));
    let values = json!({"d": {"picks": ["x"]}});
    let sent = said(&send(&mut forms, form, true, values.clone()));
    assert_eq!(forms.props(&path)["full"], json!(["d.x"]));
    forms.cleo();
    assert!(is_refused(&send(&mut forms, form, true, values.clone())));
    forms.ada();
    let request = format!("/a/{}", sent["code"].as_str().expect("a code"));
    finished(&say(&mut forms, &request, "no"));
    forms.cleo();
    assert_eq!(forms.props(&path)["full"], json!([]));
    said(&send(&mut forms, form, true, values));
}

#[test]
fn a_team_without_the_answers_does_not_learn_what_is_full() {
    let mut forms = Forms::start();
    let items = json!([{"id": "d", "kind": "one", "title": "Boat?", "options": [{"id": "x", "text": "Nine", "places": 1}]}]);
    let form = open(&mut forms, items, json!({}));
    said(&send(
        &mut forms,
        form,
        true,
        json!({"d": {"picks": ["x"]}}),
    ));
    let given = json!({"id": "person-2", "role": "edit", "team": true});
    said(&forms.put(&format!("/forms/{form}/people"), given));
    let look = format!("/forms/{form}/look");
    assert_eq!(forms.props(&look)["full"], json!(["d.x"]));
    forms.ben();
    assert_eq!(forms.props(&look)["full"], json!([]));
}

#[test]
fn title_and_introduction_are_saved_apart() {
    let mut forms = Forms::start();
    let form = forms.form_of(tea());
    forms.write(form, json!({"head": {"title": "Harbour trip"}}));
    forms.write(form, json!({"head": {"intro": "Bring a jacket"}}));
    let head = forms.props(&format!("/forms/{form}"))["sheets"]["head"].clone();
    assert_eq!(
        (&head["title"], &head["intro"]),
        (&json!("Harbour trip"), &json!("Bring a jacket"))
    );
}

#[test]
fn a_picture_nobody_uses_any_more_goes_after_a_day() {
    let mut forms = Forms::start();
    let form = forms.form_of(tea());
    let mut take = || {
        let mut held = forms.app.stand_ins();
        held.attach("sea.png", "image/png", crate::kit::PICTURE);
        drop(held);
        let answer = forms.post(&format!("/forms/{form}/pictures"), json!({}));
        said(&answer)["picture"].as_i64().expect("an id")
    };
    let (used, idle) = (take(), take());
    forms.write(form, json!({"head": {"picture": used}}));
    let count = |forms: &mut Forms| {
        let sql = r#"SELECT count(*), max("id") FROM "picture""#;
        let found = forms.app.run(|| statement(sql).one::<(i64, i64)>());
        found.expect("a count").expect("a row")
    };
    forms.app.run_job("tidy_pictures", "").expect("a first run");
    assert_eq!(count(&mut forms), (2, idle), "it can still come back");
    let earlier = || {
        let sql = r#"UPDATE "picture" SET "idle_since" = "idle_since" - interval '1 day'"#;
        statement(sql).execute()
    };
    forms.app.run(earlier).expect("a day passes");
    forms
        .app
        .run_job("tidy_pictures", "")
        .expect("a second run");
    assert_eq!(count(&mut forms), (1, used));
}
