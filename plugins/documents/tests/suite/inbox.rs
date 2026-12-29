use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use super::world::{FAX, LETTER, all_done, folder_with, names, props, shelf, started, written};

fn post(app: &mut TestApp, path: &str, body: &Value) -> Value {
    props(app.visit(Method::Post, path, body))
}

fn desk(app: &mut TestApp, person: &str, writable: bool) -> String {
    let folder = app.stand_ins().add_folder(None, "Post");
    app.stand_ins().give_file(person, &folder, writable);
    folder
}

fn upload(app: &mut TestApp, files: &[(&str, &[u8])]) -> Value {
    for (name, content) in files {
        app.stand_ins().attach(name, "application/pdf", content);
    }
    post(app, "/brought", &json!({}))
}

fn bill(number: &str) -> Vec<u8> {
    let line = format!("Rechnung Nr. {number}");
    written(&[
        "Hafenwerk GmbH",
        "Rechnungsdatum: 18.08.2025",
        &line,
        "Gesamtbetrag 1.309,00 EUR",
    ])
}

fn ids(shelf: &Value) -> Vec<i64> {
    let rows = shelf["rows"].as_array().cloned().unwrap_or_default();
    rows.iter().filter_map(|row| row["id"].as_i64()).collect()
}

#[test]
fn what_is_uploaded_lies_in_the_chosen_folder_and_waits_to_be_checked() -> acloud::Result<()> {
    let mut app = started()?;
    let asked = upload(&mut app, &[("a.pdf", LETTER)]);
    let folder = desk(&mut app, "1", true);
    post(&mut app, "/desk", &json!({ "folder": folder }));
    app.run_workers()?;
    let one = bill("HW-1");
    let sent = [
        ("Brief.pdf", one.as_slice()),
        ("Brief.pdf", FAX),
        ("notes.pdf", b"no letter".as_slice()),
    ];
    let brought = upload(&mut app, &sent);
    all_done(&mut app)?;
    let open = shelf(&mut app, "?show=open");

    assert_eq!(asked["asks"], true);
    assert_eq!(brought["added"], 2);
    assert_eq!(
        brought["refused"],
        json!([{ "name": "notes.pdf", "why": "kind" }])
    );
    assert_eq!(names(&open), ["Brief (2).pdf", "Brief.pdf"]);
    assert_eq!(open["desk"], "Post");
    Ok(())
}

#[test]
fn a_folder_is_a_desk_only_while_the_person_may_change_it() -> acloud::Result<()> {
    let mut app = started()?;
    let locked = desk(&mut app, "1", false);
    post(&mut app, "/desk", &json!({ "folder": locked }));
    let before = shelf(&mut app, "")["desk"].clone();
    let folder = desk(&mut app, "1", true);
    post(&mut app, "/desk", &json!({ "folder": folder }));
    let chosen = shelf(&mut app, "")["desk"].clone();
    app.stand_ins().take_back_file("1", &folder);
    let after = upload(&mut app, &[("a.pdf", LETTER)]);

    assert_eq!((before, chosen), (Value::Null, json!("Post")));
    assert_eq!(after["asks"], true);
    assert_eq!(shelf(&mut app, "")["desk"], Value::Null);
    Ok(())
}

#[test]
fn the_folder_of_another_person_is_neither_named_nor_filled() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = desk(&mut app, "1", true);
    post(&mut app, "/desk", &json!({ "folder": folder }));
    app.sign_in("2", "Ada");
    let refused = post(&mut app, "/desk", &json!({ "folder": folder }));
    let brought = upload(&mut app, &[("a.pdf", LETTER)]);
    let theirs = shelf(&mut app, "").to_string();
    app.sign_in("1", "Bea");
    app.run_workers()?;
    all_done(&mut app)?;

    assert!(!refused.to_string().contains("Post"), "{refused}");
    assert_eq!(brought["asks"], true);
    assert!(!theirs.contains("Post"), "{theirs}");
    assert_eq!(shelf(&mut app, "")["state"]["all"], 0);
    Ok(())
}

#[test]
fn what_is_set_aside_leaves_the_inbox_and_comes_back() -> acloud::Result<()> {
    let mut app = started()?;
    let (one, two) = (bill("HW-1"), bill("HW-2"));
    folder_with(&mut app, &[("a.pdf", &one), ("b.pdf", &two)])?;
    let all = ids(&shelf(&mut app, "?show=open"));
    app.sign_in("2", "Ada");
    post(&mut app, "/aside", &json!({ "ids": all, "on": true }));
    post(&mut app, "/aside", &json!({ "on": true }));
    app.sign_in("1", "Bea");
    assert_eq!(shelf(&mut app, "")["state"]["open"], 2);

    post(&mut app, "/aside", &json!({ "ids": [all[0]], "on": true }));
    let some = shelf(&mut app, "?show=open");
    post(&mut app, "/aside", &json!({ "on": true }));
    let none = shelf(&mut app, "?show=open");
    let aside = ids(&shelf(&mut app, "?show=aside"));
    post(&mut app, "/aside", &json!({ "ids": aside, "on": false }));

    assert_eq!(ids(&some), [all[1]]);
    assert_eq!(
        (&none["state"]["open"], &none["state"]["aside"]),
        (&json!(0), &json!(2))
    );
    assert_eq!(names(&none), Vec::<String>::new());
    assert_eq!(ids(&shelf(&mut app, "?show=open")), all);
    Ok(())
}

#[test]
fn a_confirmation_is_taken_back_with_what_it_had_set() -> acloud::Result<()> {
    let mut app = started()?;
    let one = bill("HW-1");
    folder_with(&mut app, &[("a.pdf", &one)])?;
    let id = ids(&shelf(&mut app, ""))[0];
    let own = json!({ "ids": [id], "fields": { "number": "42" } });
    post(&mut app, "/fields", &own);
    post(&mut app, "/confirmed", &json!({ "ids": [id] }));
    let sure = shelf(&mut app, "")["rows"][0]["about"].clone();
    app.sign_in("2", "Ada");
    post(&mut app, "/reopened", &json!({ "ids": [id] }));
    app.sign_in("1", "Bea");
    let still = shelf(&mut app, "")["rows"][0]["about"].clone();
    post(&mut app, "/reopened", &json!({ "ids": [id] }));
    all_done(&mut app)?;
    let back = shelf(&mut app, "?show=open")["rows"][0]["about"].clone();

    assert_eq!((&sure["checked"], &still), (&json!(true), &sure));
    assert_eq!(back["checked"], false);
    assert_eq!(back["number"], "42");
    assert_eq!(back["class"], "invoice");
    assert_eq!(
        back["proposed"],
        json!(["date", "sender", "kind", "amount"])
    );
    Ok(())
}

#[test]
fn a_built_in_kind_is_one_in_every_language() -> acloud::Result<()> {
    let mut app = started()?;
    let (one, two) = (bill("HW-1"), bill("HW-2"));
    folder_with(&mut app, &[("a.pdf", &one), ("b.pdf", &two)])?;
    let all = ids(&shelf(&mut app, ""));
    for (id, word) in all.iter().zip(["Invoice", "rechnung"]) {
        let named = json!({ "ids": [id], "fields": { "kind": word } });
        post(&mut app, "/fields", &named);
    }
    let kinds = shelf(&mut app, "")["kinds"].clone();
    let path = format!("/labels/{}", kinds[0]["id"]);
    app.visit(Method::Put, &path, &json!({ "name": "Faktura" }));
    let named = json!({ "ids": [all[0]], "fields": { "kind": "Rechnung" } });
    post(&mut app, "/fields", &named);

    let is_one = json!([{ "id": kinds[0]["id"], "name": "", "code": "invoice" }]);
    assert_eq!(kinds, is_one);
    let after = shelf(&mut app, "")["kinds"].clone();
    assert_eq!(after.as_array().map(Vec::len), Some(1));
    assert_eq!(after[0]["name"], "Faktura");
    Ok(())
}

#[test]
fn a_page_gets_only_the_files_of_its_own_rows() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = folder_with(&mut app, &[("a.pdf", LETTER)])?;
    let shown = |answer: Answer| match answer {
        Answer::Page(screen) => screen.files.len(),
        _ => 0,
    };
    let before = shown(app.visit(Method::Get, "/", &json!({})));
    app.stand_ins().take_back_file("1", &folder);
    let after = shown(app.visit(Method::Get, "/", &json!({})));
    app.sign_in("2", "Ada");
    let theirs = shown(app.visit(Method::Get, "/", &json!({})));

    assert_eq!((before, after, theirs), (1, 0, 0));
    Ok(())
}
