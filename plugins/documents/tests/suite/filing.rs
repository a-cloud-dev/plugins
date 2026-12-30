use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::world::{all_done, folder_with, give, props, shelf, started, written};

const PATTERN: &str = "{sender}/{year}/{day} {kind} {number}";

fn bill(day: &str, number: &str) -> Vec<u8> {
    written(&[
        "Hafenwerk GmbH",
        &format!("Rechnungsdatum: {day}"),
        &format!("Rechnung Nr. {number}"),
        "Gesamtbetrag 1.309,00 EUR",
    ])
}

fn target(app: &mut TestApp, person: &str, writable: bool) -> String {
    let folder = app.stand_ins().add_folder(None, "Dokumente");
    if person != "1" {
        let group = Grantee::Group("7".to_owned());
        app.stand_ins().share_file(&folder, group, writable);
    }
    app.stand_ins().give_file(person, &folder, writable);
    folder
}

fn set(app: &mut TestApp, folder: &str, pattern: &str) -> Answer {
    let sent = json!({ "folder": folder, "pattern": pattern, "language": "de" });
    app.visit(Method::Post, "/filing", &sent)
}

fn of(shelf: &Value, name: &str) -> Value {
    let rows = shelf["rows"].as_array().cloned().unwrap_or_default();
    let found = rows.into_iter().find(|row| row["name"] == name);
    found.unwrap_or_default()["filing"].clone()
}

#[test]
fn a_document_shows_where_it_would_go_only_after_it_was_set_up() -> acloud::Result<()> {
    let mut app = started()?;
    let one = bill("18.08.2025", "HW-2041");
    folder_with(&mut app, &[("a.pdf", &one), ("b.pdf", b"%PDF-broken")])?;
    let before = shelf(&mut app, "");
    let folder = target(&mut app, "1", true);
    set(&mut app, &folder, PATTERN);
    let after = shelf(&mut app, "");

    assert_eq!(
        (&before["filing"], of(&before, "a.pdf")),
        (&Value::Null, Value::Null)
    );
    assert_eq!(
        after["filing"],
        json!({ "name": "Dokumente", "pattern": PATTERN })
    );
    let wanted = json!({
        "standing": "locked", "folders": ["Hafenwerk GmbH", "2025"],
        "name": "2025-08-18 Rechnung HW-2041.pdf", "missing": [],
        "open": ["sender", "date", "kind", "number"],
    });
    assert_eq!(of(&after, "a.pdf"), wanted);
    let broken = of(&after, "b.pdf");
    assert_eq!(broken["standing"], "missing");
    assert_eq!(
        broken["missing"],
        json!(["date", "sender", "kind", "number"])
    );
    app.visit(Method::Delete, "/filing", &json!({}));
    assert_eq!(shelf(&mut app, "")["filing"], Value::Null);
    Ok(())
}

#[test]
fn a_name_is_never_given_twice_and_what_lies_right_stays() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = target(&mut app, "1", true);
    let sender = app.stand_ins().add_folder(Some(&folder), "Hafenwerk GmbH");
    let one = bill("18.08.2025", "HW-1");
    let two = bill("19.08.2025", "HW-2");
    let files = [
        (&sender, "Rechnung.pdf", &one),
        (&folder, "x.pdf", &two),
        (&folder, "y.pdf", &two),
    ];
    for (place, name, content) in files {
        app.stand_ins().add_file(Some(place), name, content);
    }
    set(&mut app, &folder, "{sender}/{kind}");
    app.run_workers()?;
    all_done(&mut app)?;
    let shown = shelf(&mut app, "");
    let mut names: Vec<String> = ["x.pdf", "y.pdf"]
        .map(|name| of(&shown, name)["name"].to_string())
        .to_vec();
    names.sort();

    assert_eq!(of(&shown, "Rechnung.pdf")["standing"], "there");
    assert_eq!(of(&shown, "x.pdf")["standing"], "ready");
    assert_eq!(names, ["\"Rechnung (2).pdf\"", "\"Rechnung (3).pdf\""]);
    Ok(())
}

#[test]
fn a_pattern_can_be_tried_before_it_is_kept() -> acloud::Result<()> {
    let mut app = started()?;
    let one = bill("18.08.2025", "HW-2041");
    folder_with(&mut app, &[("a.pdf", &one)])?;
    let id = shelf(&mut app, "")["rows"][0]["id"].clone();
    let ask = |app: &mut TestApp, language: &str| {
        let query = format!("?pattern=%7Bkind%7D%20%7Bname%7D&language={language}&ids={id}");
        props(app.visit(Method::Get, &format!("/filing/tried{query}"), &json!({})))
    };

    assert_eq!(ask(&mut app, "de")[0]["name"], "Rechnung a.pdf");
    assert_eq!(ask(&mut app, "en")[0]["name"], "Invoice a.pdf");
    assert_eq!(shelf(&mut app, "")["filing"], Value::Null);
    app.sign_in("2", "Bea");
    assert_eq!(ask(&mut app, "de"), json!([]));
    Ok(())
}

#[test]
fn only_a_folder_that_may_be_changed_and_a_working_pattern_are_kept() -> acloud::Result<()> {
    let mut app = started()?;
    let locked = target(&mut app, "1", false);
    let open = target(&mut app, "1", true);
    set(&mut app, &locked, PATTERN);
    set(&mut app, &open, "{sender}/{what}");
    let before = shelf(&mut app, "")["filing"].clone();
    let name = |app: &mut TestApp, folder: &str| {
        let path = format!("/filing/folder?folder={folder}");
        props(app.visit(Method::Get, &path, &json!({})))
    };
    let named = name(&mut app, &open);
    let hidden = app.stand_ins().add_folder(None, "Geheim");
    let unnamed = name(&mut app, &hidden);
    set(&mut app, &open, PATTERN);
    let kept = shelf(&mut app, "")["filing"].clone();
    app.stand_ins().take_back_file("1", &open);
    let after = shelf(&mut app, "")["filing"].clone();

    assert_eq!((before, after), (Value::Null, Value::Null));
    assert_eq!(kept["pattern"], PATTERN);
    assert_eq!(named, "Dokumente");
    assert!(!unnamed.to_string().contains("Geheim"));
    Ok(())
}

#[test]
fn names_one_person_gave_are_in_no_proposal_of_another() -> acloud::Result<()> {
    let mut app = started()?;
    let one = bill("18.08.2025", "HW-2041");
    app.sign_in("1", "Ada");
    let folder = folder_with(&mut app, &[("a.pdf", &one)])?;
    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    let id = shelf(&mut app, "")["rows"][0]["id"].clone();
    let fields = json!({ "sender": "Geheimname", "kind": "Geheimart" });
    let own = target(&mut app, "1", true);
    set(&mut app, &own, "{sender}/{kind}");
    app.visit(
        Method::Post,
        "/fields",
        &json!({ "ids": [id], "fields": fields }),
    );
    let mine = shelf(&mut app, "");
    app.sign_in("2", "Bea");
    give(&mut app, "2", &folder);
    all_done(&mut app)?;
    let unset = shelf(&mut app, "")["filing"].clone();
    let other = target(&mut app, "2", true);
    set(&mut app, &other, "{sender}/{kind}");
    app.run_workers()?;
    all_done(&mut app)?;
    let theirs = shelf(&mut app, "");

    assert_eq!(of(&mine, "a.pdf")["folders"], json!(["Geheimname"]));
    assert_eq!(unset, Value::Null);
    assert_eq!(of(&theirs, "a.pdf")["folders"], json!(["Hafenwerk GmbH"]));
    assert!(!theirs.to_string().contains("Geheim"));
    Ok(())
}
