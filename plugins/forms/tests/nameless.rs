use acloud::blobs;
use acloud::db::statement;
use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Forms, said};
use crate::reading::{attached, open, send, tea};
use crate::results::exported;

#[test]
fn a_file_without_names_is_kept_under_a_plain_name() {
    let mut forms = Forms::start();
    let items = json!([{"id": "f", "kind": "file", "title": "Your plan"}]);
    let form = open(&mut forms, items, json!({"names": false}));
    let file = attached(&mut forms, "plan-of-ben-cole.pdf");
    said(&send(
        &mut forms,
        form,
        false,
        json!({"f": {"files": [file]}}),
    ));
    let sent = file["id"].as_str().expect("an id").to_owned();
    let kept = || {
        let sql = r#"SELECT "blob", "given"::text FROM "answer_file" AS "f" JOIN "answer" AS "a" ON "a"."id" = "f"."answer""#;
        let (blob, given): (String, String) = statement(sql).one()?.expect("a file");
        let held = blobs::get(&blob)?;
        acloud::Result::Ok((held.name.clone(), held.bytes()?, blob, given))
    };
    let (name, bytes, blob, given) = forms.app.run(kept).expect("the file is there");
    assert_eq!(name, "1.pdf");
    assert_eq!(bytes, b"plan-of-ben-cole.pdf");
    assert!(blob != sent && !given.contains(&format!("\"{sent}\"")));
    let held = forms.app.stand_ins();
    assert!(!held.blob(&sent).is_some_and(|(_, is_kept)| is_kept));
}

#[test]
fn sixty_files_of_the_same_name_all_arrive() {
    let mut forms = Forms::start();
    let items = json!([{"id": "f", "kind": "file", "title": "Your plan"}]);
    let form = open(&mut forms, items, json!({"names": false}));
    for _ in 0..60 {
        let file = attached(&mut forms, "plan.pdf");
        said(&send(
            &mut forms,
            form,
            false,
            json!({"f": {"files": [file]}}),
        ));
    }
    let folder = {
        let mut held = forms.app.stand_ins();
        let folder = held.add_folder(None, "Festival");
        held.give_file("1", &folder, true);
        folder
    };
    let path = format!("/forms/{form}/table");
    let mut made = said(&forms.post(&path, json!({"folder": folder, "files": true})));
    for _ in 0..10 {
        if made["more"] == false {
            break;
        }
        made = said(&forms.put(&path, json!({})));
    }
    assert_eq!(made["more"], false);
    let list = forms.props(&format!("/forms/{form}/answers"));
    assert_eq!(list["linked"]["missing"], 0);
    let copied = || statement(r#"SELECT count(*) FROM "copied""#).one::<(i64,)>();
    let copied = forms.app.run(copied).expect("a count").expect("a row").0;
    assert_eq!(copied, 60);
}

#[test]
fn a_file_that_cannot_be_read_does_not_stop_the_table() {
    let mut forms = Forms::start();
    let items = json!([{"id": "f", "kind": "file", "title": "Your plan"}]);
    let form = open(&mut forms, items, json!({}));
    for name in ["one.pdf", "two.pdf"] {
        let file = attached(&mut forms, name);
        said(&send(
            &mut forms,
            form,
            true,
            json!({"f": {"files": [file]}}),
        ));
    }
    let lose = || {
        statement(r#"UPDATE "answer_file" SET "blob" = 'gone' WHERE "name" = 'one.pdf'"#).execute()
    };
    forms.app.run(lose).expect("the file is lost");
    let folder = {
        let mut held = forms.app.stand_ins();
        let folder = held.add_folder(None, "Festival");
        held.give_file("1", &folder, true);
        folder
    };
    let path = format!("/forms/{form}/table");
    let made = said(&forms.post(&path, json!({"folder": folder, "files": true})));
    assert_eq!(made["more"], false);
    let list = forms.props(&format!("/forms/{form}/answers"));
    assert_eq!(list["linked"]["missing"], 1);
    assert_eq!(list["linked"]["stale"], false);
}

#[test]
fn without_names_answers_come_into_sight_in_fives() {
    let mut forms = Forms::start();
    let items = json!([
        {"id": "t", "kind": "short", "title": "Tea?"},
        {"id": "f", "kind": "file", "title": "Your plan"}
    ]);
    let form = open(&mut forms, items, json!({"names": false}));
    let path = format!("/forms/{form}/answers");
    for (count, shown) in [
        (1, 0),
        (2, 0),
        (3, 0),
        (4, 0),
        (5, 5),
        (6, 5),
        (9, 5),
        (10, 10),
    ] {
        let sql = r#"SELECT count(*) FROM "answer""#;
        let held = forms.app.run(|| statement(sql).one::<(i64,)>());
        let held = held.expect("a count").expect("a row").0;
        for at in held..count {
            let file = attached(&mut forms, "plan.pdf");
            let values = json!({"t": {"text": format!("cup {at}")}, "f": {"files": [file]}});
            said(&send(&mut forms, form, false, values));
        }
        let page = forms.props(&format!("{path}?part=list"));
        assert_eq!(page["total"], json!(shown), "{count}");
        assert_eq!(page["hidden"], json!(count - shown), "{count}");
        assert_eq!(page["rows"].as_array().map(Vec::len), Some(shown as usize));
        let text = String::from_utf8(exported(&mut forms, form, "csv").1).expect("text");
        assert_eq!(text.lines().count(), 1 + shown as usize);
        let last = format!("cup {}", count - 1);
        if count > shown {
            assert!(!text.contains(&last));
            let summary = forms.props(&path).to_string();
            assert!(!summary.contains(&last));
        }
    }
    let page = forms.props(&format!("{path}?part=list"));
    let keys: Vec<&str> = page["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .filter_map(|row| row["said"][1]["files"][0][0].as_str())
        .collect();
    assert_eq!(keys.len(), 10);
    assert!(keys.iter().all(|key| key.len() > 20), "{keys:?}");
}

#[test]
fn an_answer_not_yet_in_sight_is_not_found() {
    let mut forms = Forms::start();
    let form = open(&mut forms, tea(), json!({"names": false}));
    said(&send(
        &mut forms,
        form,
        false,
        json!({"t": {"text": "Mint"}}),
    ));
    let code = || statement(r#"SELECT "code" FROM "answer""#).one::<(String,)>();
    let code = forms.app.run(code).expect("a code").expect("a row").0;
    assert_eq!(forms.get(&format!("/a/{code}")), Answer::NotFound);
    let one = format!("/forms/{form}/answers/{code}");
    assert_eq!(forms.delete(&one), Answer::NotFound);
}
