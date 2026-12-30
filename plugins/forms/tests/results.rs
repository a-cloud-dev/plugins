use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, json};

use crate::kit::{Forms, finished, is_refused, said};

fn open_form(forms: &mut Forms, items: Value, rules: Value) -> i64 {
    let form = forms.form_of(items);
    finished(&forms.put(&format!("/forms/{form}/rules"), rules));
    finished(&forms.put(&format!("/forms/{form}/state"), json!({"state": "open"})));
    said(&forms.put(&format!("/forms/{form}/wide"), json!({"wide": true})));
    form
}

fn registration() -> Value {
    let option = |id: &str, text: &str| json!({"id": id, "text": text});
    json!([
        {"id": "n", "kind": "short", "title": "Name"},
        {"id": "m", "kind": "short", "title": "Mail", "check": {"like": "mail"}},
        {"id": "d", "kind": "one", "title": "Day", "options": [option("fr", "Friday"), option("sa", "Saturday")], "other": true},
        {"id": "h", "kind": "many", "title": "Help", "options": [option("k", "Kitchen"), option("s", "Stage")]},
        {"id": "z", "kind": "drop", "title": "Size", "options": [option("s", "S"), option("l", "L")]},
        {"id": "a", "kind": "scale", "title": "Again?", "low": 0, "high": 10},
        {"id": "f", "kind": "stars", "title": "Food", "high": 5},
        {"id": "g", "kind": "grid", "title": "Happy", "rows": [{"id": "m", "text": "Music"}], "options": [option("y", "Yes"), option("n", "No")]},
        {"id": "c", "kind": "number", "title": "Guests"},
        {"id": "t", "kind": "date", "title": "Arrival"},
        {"id": "u", "kind": "time", "title": "Time"},
        {"id": "p", "kind": "address", "title": "Tickets to"}
    ])
}

fn filled(at: u32) -> Value {
    json!({"names": true, "values": {
        "n": {"text": format!("Guest {at}")},
        "m": {"text": format!("guest{at}@example.org")},
        "d": if at.is_multiple_of(4) { json!({"other": "Sunday"}) } else { json!({"picks": [if at.is_multiple_of(2) { "fr" } else { "sa" }]}) },
        "h": {"picks": ["k", "s"]},
        "z": {"picks": ["l"]},
        "a": {"number": at % 11},
        "f": {"number": 4},
        "g": {"lines": {"m": ["y"]}},
        "c": {"text": (at % 3).to_string()},
        "t": {"text": "2027-06-04"},
        "u": {"text": "10:30"},
        "p": {"place": {"street": "Quay 1", "postcode": "20457", "city": "Hamburg", "country": ""}}
    }})
}

pub fn exported(forms: &mut Forms, form: i64, kind: &str) -> (String, Vec<u8>) {
    let path = format!("/forms/{form}/export?kind={kind}");
    let answer = forms.get(&path);
    let Answer::Page(screen) = answer else {
        panic!("no file: {answer:?}");
    };
    let file = screen
        .files
        .iter()
        .find(|file| file.key == "export")
        .expect("a file");
    let FileSource::Blob(id) = file.source.clone() else {
        panic!("a file of the app");
    };
    let bytes = forms
        .app
        .stand_ins()
        .blob(&id)
        .expect("its bytes")
        .0
        .to_vec();
    (id, bytes)
}

#[test]
fn two_hundred_answers_to_twelve_questions_add_up_and_become_a_table() {
    let mut forms = Forms::start();
    let form = open_form(&mut forms, registration(), json!({}));
    for at in 0..200 {
        said(&forms.post(&format!("/f/{form}"), filled(at)));
    }
    let page = forms.props(&format!("/forms/{form}/answers"));
    assert_eq!(page["total"], json!(200));
    let summary = &page["summary"];
    assert_eq!(summary.as_array().map(Vec::len), Some(12));
    let days: Vec<&Value> = summary[2]["bars"]
        .as_array()
        .expect("bars")
        .iter()
        .map(|bar| &bar["count"])
        .collect();
    assert_eq!(days, [&json!(50), &json!(100), &json!(50)]);
    assert_eq!(summary[6]["average"], json!(4.0));
    assert_eq!(summary[7]["lanes"][0]["counts"], json!([200]));

    let (_, csv) = exported(&mut forms, form, "csv");
    let csv = String::from_utf8(csv).expect("text");
    assert_eq!(csv.lines().count(), 201);
    assert!(csv.contains("\"Guest 7\";\"guest7@example.org\";\"Saturday\";\"Kitchen, Stage\""));
    let (_, excel) = exported(&mut forms, form, "xlsx");
    assert!(excel.starts_with(b"PK"));
    if let Ok(place) = std::env::var("FORMS_TABLE") {
        std::fs::write(place, excel).expect("the table is written");
    }
}

#[test]
fn a_text_that_looks_like_a_formula_stays_a_text() {
    let mut forms = Forms::start();
    let form = open_form(
        &mut forms,
        json!([{"id": "n", "kind": "short", "title": "=Name"}]),
        json!({}),
    );
    for text in ["=1+1", "+1", "-1", "@SUM(A1)", "a \"b\"; c"] {
        let answer = json!({"names": true, "values": {"n": {"text": text}}});
        said(&forms.post(&format!("/f/{form}"), answer));
    }
    let csv = String::from_utf8(exported(&mut forms, form, "csv").1).expect("text");
    for safe in [
        "\"'=Name\"",
        "\"'=1+1\"",
        "\"'+1\"",
        "\"'-1\"",
        "\"'@SUM(A1)\"",
        "\"a \"\"b\"\"; c\"",
    ] {
        assert!(csv.contains(safe), "{safe} in {csv}");
    }
}

#[test]
fn answers_are_only_for_those_who_may_see_them() {
    let mut forms = Forms::start();
    let form = open_form(&mut forms, registration(), json!({}));
    said(&forms.post(&format!("/f/{form}"), filled(1)));
    let path = format!("/forms/{form}/answers");
    let answer = forms.get(&format!("{path}?part=list"));
    let Answer::Page(screen) = answer else {
        panic!("the maker sees them");
    };
    let shown: Value = acloud::serde_json::from_str(&screen.props).expect("JSON");
    assert_eq!(shown["rows"][0]["name"], json!("Ada Berg"));
    let code = shown["rows"][0]["code"]
        .as_str()
        .expect("a code")
        .to_owned();
    let give = |role: &str| json!({"id": "person-2", "role": role, "team": true});
    said(&forms.put(&format!("/forms/{form}/people"), give("edit")));
    forms.ben();
    let one = format!("{path}/{code}");
    assert_eq!(forms.get(&path), Answer::Denied);
    assert_eq!(forms.delete(&one), Answer::Denied);
    forms.cleo();
    assert_eq!(forms.get(&path), Answer::NotFound);
    assert_eq!(forms.delete(&one), Answer::NotFound);
    forms.ada();
    let other = forms.blank();
    assert_eq!(
        forms.delete(&format!("/forms/{other}/answers/{code}")),
        Answer::NotFound
    );
    forms.delete(&one);
    assert_eq!(forms.props(&path)["total"], json!(0));
}

#[test]
fn without_names_the_list_tells_neither_person_nor_time() {
    let mut forms = Forms::start();
    let form = open_form(
        &mut forms,
        json!([{"id": "n", "kind": "short", "title": "Tea"}]),
        json!({"names": false}),
    );
    for text in ["one", "two", "three"] {
        let answer = json!({"names": false, "values": {"n": {"text": text}}});
        said(&forms.ben().post(&format!("/f/{form}"), answer));
    }
    let named = json!({"names": true, "values": {}});
    assert!(is_refused(&forms.post(&format!("/f/{form}"), named)));
    forms.ada();
    let csv = String::from_utf8(exported(&mut forms, form, "csv").1).expect("text");
    assert_eq!(csv.lines().next(), Some("\u{feff}\"Tea\""));
    let path = format!("/forms/{form}/answers");
    let Answer::Page(screen) = forms.get(&format!("{path}?part=list")) else {
        panic!("the list opens");
    };
    assert!(!screen.props.contains("Ben"));
    let shown: Value = acloud::serde_json::from_str(&screen.props).expect("JSON");
    let rows = shown["rows"].as_array().expect("rows");
    assert!(
        rows.iter()
            .all(|row| row["sent_at"].is_null() && row["name"].is_null())
    );
    let codes: Vec<&str> = rows.iter().filter_map(|row| row["code"].as_str()).collect();
    assert!(codes.is_sorted_by(|one, next| one > next), "a mixed order");
}

#[test]
fn the_same_words_stand_once_with_how_often_they_were_said() {
    let mut forms = Forms::start();
    let items = json!([{"id": "t", "kind": "short", "title": "Drink"}]);
    let form = open_form(&mut forms, items, json!({}));
    for drink in ["Milk", "Tea", "Water", "Tea"] {
        let sent = json!({"names": true, "values": {"t": {"text": drink}}});
        said(&forms.post(&format!("/f/{form}"), sent));
    }
    let words = forms.props(&format!("/forms/{form}/answers"))["summary"][0]["words"].clone();
    let expected = json!([{"label": "Tea", "count": 2}, {"label": "Water", "count": 1}, {"label": "Milk", "count": 1}]);
    assert_eq!(words, expected);
}
