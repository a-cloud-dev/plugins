use crate::kit::{Kit, card, value};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

#[track_caller]
fn looked_at(kit: &mut Kit, path: &str) -> String {
    match kit.get(path) {
        Answer::Redirect(path) => path,
        other => panic!("not opened but {other:?}"),
    }
}

fn given(kit: &mut Kit, name: &str, text: &str) -> String {
    let mut held = kit.app.stand_ins();
    let id = held.add_file(None, name, text.as_bytes());
    held.give_file("1", &id, false);
    id
}

fn finish(kit: &mut Kit, path: &str, way: Value) -> Value {
    assert_eq!(kit.post(path, way), Answer::Done);
    while kit.props(path)["report"]["done"] == false {
        assert_eq!(kit.post(&format!("{path}/next"), json!({})), Answer::Done);
    }
    kit.props(path)["report"].clone()
}

fn people() -> String {
    [
        card("a", "Ida Lund", "EMAIL:ida@example.com"),
        card("b", "Ben Holm", "TEL:+49 1555 0117915"),
        card("c", "Eve Falk", "ORG:Hafen;"),
        "BEGIN:VCARD\r\nVERSION:3.0\r\nTEL:\r\nEND:VCARD\r\n".to_owned(),
    ]
    .concat()
}

fn states(report: &Value) -> Vec<String> {
    let rows = report["sight"]["rows"].as_array().cloned();
    let rows = rows.unwrap_or_default().into_iter();
    rows.map(|row| row["state"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn a_file_of_files_is_looked_at_before_anybody_is_taken_in() {
    let mut kit = Kit::start();
    let ida = kit.create(
        json!({"name": "Ida Lund", "emails": [{"label": "home", "value": "ida@example.com"}]}),
    );
    let file = given(&mut kit, "people.vcf", &people());
    let path = looked_at(&mut kit, &format!("/open/{file}"));
    let report = kit.props(&path)["report"].clone();
    assert_eq!(
        (&report["total"], &report["begun"]),
        (&json!(4), &json!(false))
    );
    assert_eq!(states(&report), ["same", "new", "new", "nameless"]);
    assert_eq!(
        (&report["looked"], &report["fresh"], &report["same"]),
        (&json!(4), &json!(2), &json!(1))
    );
    assert_eq!(report["sight"]["rows"][0]["like"], ida);
    assert_eq!(kit.post(&format!("{path}/next"), json!({})), Answer::Done);
    assert_eq!(kit.names("/"), ["Ida Lund"]);

    let report = finish(&mut kit, &path, json!({"label": "Fair"}));
    assert_eq!(
        (&report["created"], &report["alike"]),
        (&json!(3), &json!(1))
    );
    let step = report["step"].as_str().expect("a step").to_owned();
    assert_eq!(
        kit.props(&format!("/merge?of={step}"))["suggestions"]["total"],
        1
    );
    assert_eq!(kit.props("/merge?of=other")["suggestions"]["total"], 0);
    kit.post("/undo", json!({"step": step}));
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    assert_eq!(kit.props(&path)["report"]["undone"], true);
}

#[test]
fn who_is_there_already_can_be_left_out() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Ida Lund"}));
    kit.create(
        json!({"name": "Ben Holm", "phones": [{"label": "work", "value": "01555 0117915"}]}),
    );
    let file = given(&mut kit, "people.vcf", &people());
    let path = looked_at(&mut kit, &format!("/open/{file}"));
    let before = kit.props(&path)["report"].clone();
    assert_eq!(states(&before), ["same_name", "same", "new", "nameless"]);
    let report = finish(&mut kit, &path, json!({"without_alike": true}));
    assert_eq!(
        (&report["created"], &report["skipped"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(
        kit.names("/"),
        ["Ben Holm", "Eve Falk", "Ida Lund", "Ida Lund"]
    );
}

#[test]
fn an_import_takes_as_many_people_as_the_look_promised() {
    let mut kit = Kit::start();
    let twin = |n: usize| if n == 240 { 3 } else { n };
    let people = (0..250).map(|n| {
        let person = twin(n);
        card(
            &format!("p{n}"),
            &format!("Pia{person:03} Berg"),
            &format!("EMAIL:pia{person}@example.org\n"),
        )
    });
    let people: String = people.collect();
    let file = given(&mut kit, "people.vcf", &people);
    let path = looked_at(&mut kit, &format!("/open/{file}"));
    let mut before = kit.props(&path)["report"].clone();
    while before["looked"] != before["total"] {
        assert_eq!(kit.post(&format!("{path}/next"), json!({})), Answer::Done);
        before = kit.props(&path)["report"].clone();
    }
    let report = finish(&mut kit, &path, json!({"without_alike": true}));
    assert_eq!(
        (&before["fresh"], &report["created"]),
        (&json!(250), &json!(250))
    );
    assert_eq!(report["alike"], 1);
}

#[test]
fn a_look_belongs_to_one_person_and_leaves_nothing_behind() {
    let mut kit = Kit::start();
    let file = given(&mut kit, "people.vcf", &people());
    let path = looked_at(&mut kit, &format!("/open/{file}"));
    assert!(!matches!(kit.ben().get(&path), Answer::Page(_)));
    assert!(!matches!(kit.post(&path, json!({})), Answer::Done));
    kit.ada();
    assert_eq!(
        kit.delete(&path, json!({})),
        Answer::Redirect("/exchange".to_owned())
    );
    assert!(!matches!(kit.get(&path), Answer::Page(_)));
    assert!(kit.names("/").is_empty());
}

#[test]
fn a_file_that_is_no_file_of_contacts_says_so() {
    let mut kit = Kit::start();
    let file = given(&mut kit, "notes.vcf", "hello");
    for path in [format!("/open/{file}"), "/open/987654".to_owned()] {
        assert_ne!(kit.props(&path)["problem"], "", "{path}");
    }
    let answer = kit.post("/import", json!({"file": "987654"}));
    assert!(
        matches!(&answer, Answer::Invalid(why) if why[0].0 == "files"),
        "{answer:?}"
    );
    let file = given(&mut kit, "people.csv", "First Name,Last Name\nIda,Lund\n");
    assert!(matches!(
        kit.post("/import", json!({"file": file})),
        Answer::Redirect(_)
    ));
}

#[test]
fn an_export_is_saved_to_a_folder_of_files_in_both_versions() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Ida Lund", "birthday": "--04-12", "phones": [{"label": "mobile", "value": "+49 1555 0117915"}]}));
    let (folder, closed) = {
        let mut held = kit.app.stand_ins();
        let (folder, closed) = (
            held.add_folder(None, "Lists"),
            held.add_folder(None, "Closed"),
        );
        held.give_file("1", &folder, true);
        held.give_file("1", &closed, false);
        (folder, closed)
    };
    for (format, version, name) in [
        ("vcard", "VERSION:3.0", "contacts.vcf"),
        ("vcard4", "VERSION:4.0", "contacts (2).vcf"),
    ] {
        let Answer::Redirect(path) = kit.post("/export", json!({"format": format})) else {
            panic!("not begun")
        };
        let saved = value(kit.post(&format!("{path}/save"), json!({"folder": folder})));
        assert_eq!(
            (&saved["name"], &saved["folder"]),
            (&json!(name), &json!("Lists"))
        );
        let node = saved["node"].as_str().unwrap_or_default().to_owned();
        kit.app.stand_ins().give_file("1", &node, false);
        let text = kit
            .app
            .run(|| acloud::files::open(&node)?.bytes())
            .expect("the file");
        let text = String::from_utf8(text).expect("text");
        assert!(
            text.contains(version) && text.contains("Ida Lund"),
            "{text}"
        );

        let answer = kit.post(&format!("{path}/save"), json!({"folder": closed}));
        assert!(
            matches!(&answer, Answer::Invalid(why) if why[0].0 == "folder"),
            "{answer:?}"
        );
        assert!(!matches!(
            kit.ben()
                .post(&format!("{path}/save"), json!({"folder": folder})),
            Answer::Data(_)
        ));
        kit.ada();
    }
}

#[test]
fn a_photo_is_shown_out_of_files_before_it_is_cut() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    let file = given(&mut kit, "ida.png", "a picture");
    for path in [
        format!("/new?picture={file}"),
        format!("/c/{id}/edit?picture={file}"),
    ] {
        let Answer::Page(page) = kit.get(&path) else {
            panic!("no page at {path}");
        };
        let keys: Vec<&str> = page.files.iter().map(|one| one.key.as_str()).collect();
        assert_eq!(keys, ["picked"], "{path}");
    }
    assert_eq!(kit.props("/new")["picture"], "");
}
