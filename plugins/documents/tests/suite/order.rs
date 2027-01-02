use acloud::Timestamp;
use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::world::{all_done, folder_with, give, names, settle, shelf, started, written};

pub fn bill(from: &str, day: &str, number: &str, thing: &str) -> Vec<u8> {
    written(&[
        from,
        "Frau Käthe Süßmilch",
        &format!("Rechnungsdatum: {day}"),
        &format!("Rechnung Nr. {number}"),
        "Sehr geehrte Damen und Herren,",
        thing,
        "Gesamtbetrag 1.309,00 EUR",
        "Mit freundlichen Grüßen",
        from,
    ])
}

pub fn three(app: &mut TestApp) -> acloud::Result<String> {
    let one = bill(
        "Hafenwerk GmbH",
        "18.08.2025",
        "HW-2041",
        "Reparatur der Bremsen",
    );
    let two = bill(
        "Hafenwerk GmbH",
        "19.09.2025",
        "HW-2099",
        "neue Winterreifen bestellt",
    );
    let three = bill(
        "Tischlerei Öhlmann",
        "01.02.2024",
        "4711-08",
        "ein Schrank aus Eiche",
    );
    let files = [
        ("a.pdf", one.as_slice()),
        ("b.pdf", two.as_slice()),
        ("c.pdf", three.as_slice()),
    ];
    folder_with(app, &files)
}

pub fn learnt(app: &mut TestApp) -> acloud::Result<()> {
    app.run(|| {
        statement(r#"UPDATE "document" SET "taught" = $1 WHERE "taught" IS NOT NULL"#)
            .bind(Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    all_done(app)
}

pub fn row(app: &mut TestApp, name: &str) -> Value {
    let all = shelf(app, "");
    let rows = all["rows"].as_array().cloned().unwrap_or_default();
    let found = rows.into_iter().find(|row| row["name"] == name);
    found.unwrap_or_default()
}

pub fn post(app: &mut TestApp, path: &str, body: &Value) -> Answer {
    app.visit(Method::Post, path, body)
}

pub fn confirm(app: &mut TestApp, name: &str) {
    let id = row(app, name)["id"].clone();
    post(app, "/confirmed", &json!({ "ids": [id] }));
}

#[test]
fn the_letter_proposes_its_fields_and_is_sorted_by_its_own_day() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let one = row(&mut app, "a.pdf");

    assert_eq!(names(&shelf(&mut app, "")), ["b.pdf", "a.pdf", "c.pdf"]);
    assert_eq!(one["date"], "2025-08-18");
    let about = json!({
        "amount": 130_900, "currency": "EUR", "number": "HW-2041", "named": "Hafenwerk GmbH",
        "class": "invoice", "maybe": [], "doubted": [], "checked": false, "dated": true,
        "proposed": ["date", "sender", "kind", "amount", "number"],
    });
    assert_eq!(one["about"], about);
    assert_eq!(names(&shelf(&mut app, "?to=2024-12-31")), ["c.pdf"]);
    assert_eq!(names(&shelf(&mut app, "?show=open")).len(), 3);
    Ok(())
}

#[test]
fn what_is_confirmed_is_a_fact_and_stays_one() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    let fields = json!({ "amount": "12,5 CHF", "number": "", "date": "2025-08-20" });
    post(
        &mut app,
        "/fields",
        &json!({ "ids": [id], "fields": fields }),
    );
    confirm(&mut app, "a.pdf");
    learnt(&mut app)?;
    let one = row(&mut app, "a.pdf");
    let all = shelf(&mut app, "");

    assert_eq!(one["date"], "2025-08-20");
    assert_eq!(one["about"]["amount"], 1_250);
    assert_eq!(one["about"]["currency"], "CHF");
    assert_eq!(one["about"]["number"], Value::Null);
    assert_eq!(one["about"]["proposed"], json!([]));
    assert_eq!(one["about"]["checked"], true);
    assert_eq!(one["sender"], all["senders"][0]["id"]);
    assert_eq!(all["senders"][0]["name"], "Hafenwerk GmbH");
    assert_eq!(all["kinds"][0]["code"], "invoice");
    assert_eq!(all["kinds"][0]["name"], "");
    assert_eq!(all["state"]["open"], 2);
    Ok(())
}

#[test]
fn a_correction_teaches_the_next_letter_of_the_same_sender() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    let fields = json!({ "sender": "Autohaus", "kind": "Werkstatt" });
    post(
        &mut app,
        "/fields",
        &json!({ "ids": [id], "fields": fields }),
    );
    post(
        &mut app,
        "/tags",
        &json!({ "ids": [id], "tag": "Auto", "on": true }),
    );
    learnt(&mut app)?;
    let all = shelf(&mut app, "");
    let (two, three) = (row(&mut app, "b.pdf"), row(&mut app, "c.pdf"));

    assert_eq!(two["sender"], all["senders"][0]["id"]);
    assert_eq!(two["about"]["maybe"], json!([all["tags"][0]["id"]]));
    assert_eq!(two["tags"], json!([]));
    assert!(two["about"]["proposed"].to_string().contains("sender"));
    assert_eq!(three["sender"], Value::Null);
    assert_eq!(three["about"]["named"], "Tischlerei Öhlmann");
    let by_sender = format!("?sender={}", all["senders"][0]["id"]);
    assert_eq!(names(&shelf(&mut app, &by_sender)), ["b.pdf", "a.pdf"]);
    Ok(())
}

#[test]
fn a_rule_works_on_old_and_new_letters_and_does_not_insist() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let rule = json!({ "words": "winterreifen", "tag": "Auto", "kind": "Werkstatt" });
    post(&mut app, "/rules", &rule);
    all_done(&mut app)?;
    let two = row(&mut app, "b.pdf");
    let all = shelf(&mut app, "");
    let tag = all["tags"][0]["id"].clone();
    assert_eq!(two["tags"], json!([tag]));
    assert_eq!(two["kind"], all["kinds"][0]["id"]);
    assert!(!two["about"]["proposed"].to_string().contains("kind"));
    assert_eq!(names(&shelf(&mut app, &format!("?tag={tag}"))), ["b.pdf"]);

    post(
        &mut app,
        "/tags",
        &json!({ "ids": [two["id"]], "tag": "Auto", "on": false }),
    );
    let new = bill(
        "Reifen Lindqvist",
        "01.10.2025",
        "88123",
        "vier Winterreifen",
    );
    app.stand_ins().add_file(Some(&folder), "d.pdf", &new);
    settle(&mut app)?;
    learnt(&mut app)?;

    assert_eq!(row(&mut app, "b.pdf")["tags"], json!([]));
    assert_eq!(row(&mut app, "d.pdf")["tags"], json!([tag]));
    Ok(())
}

#[test]
fn a_rule_about_a_sender_only_proposes_until_the_sender_is_sure() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let rule = json!({ "sender": "Hafenwerk GmbH", "words": "bremsen", "tag": "Auto" });
    post(&mut app, "/rules", &rule);
    all_done(&mut app)?;
    let before = row(&mut app, "a.pdf");
    let tag = shelf(&mut app, "")["tags"][0]["id"].clone();
    confirm(&mut app, "a.pdf");
    learnt(&mut app)?;

    assert_eq!(
        (&before["tags"], &before["about"]["maybe"]),
        (&json!([]), &json!([tag]))
    );
    assert_eq!(row(&mut app, "a.pdf")["tags"], json!([tag]));
    assert_eq!(row(&mut app, "b.pdf")["tags"], json!([]));

    app.visit(Method::Delete, &format!("/labels/{tag}"), &json!({}));
    all_done(&mut app)?;
    assert_eq!(shelf(&mut app, "")["rules"], json!([]));
    Ok(())
}

fn team(app: &mut TestApp) -> acloud::Result<()> {
    let folder = app.stand_ins().add_folder(None, "Team");
    let one = bill(
        "Hafenwerk GmbH",
        "18.08.2025",
        "HW-2041",
        "Reparatur der Bremsen",
    );
    let two = bill(
        "Hafenwerk GmbH",
        "19.09.2025",
        "HW-2099",
        "neue Winterreifen bestellt",
    );
    app.stand_ins().add_file(Some(&folder), "a.pdf", &one);
    app.stand_ins().add_file(Some(&folder), "b.pdf", &two);
    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    give(app, "1", &folder);
    app.sign_in("2", "Ada");
    give(app, "2", &folder);
    all_done(app)
}

#[test]
fn what_one_person_taught_never_reaches_another() -> acloud::Result<()> {
    let mut app = started()?;
    team(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    let fields = json!({ "sender": "Geheimname", "kind": "Geheimart", "amount": "7,77" });
    post(
        &mut app,
        "/fields",
        &json!({ "ids": [id], "fields": fields }),
    );
    post(
        &mut app,
        "/rules",
        &json!({ "words": "bremsen", "tag": "Geheimwort" }),
    );
    learnt(&mut app)?;
    let own = shelf(&mut app, "");
    app.sign_in("1", "Bea");
    learnt(&mut app)?;
    let other = shelf(&mut app, "");

    assert!(own.to_string().contains("Geheimname") && own.to_string().contains("Geheimwort"));
    assert!(!other.to_string().contains("Geheim"), "{other}");
    assert!(!other.to_string().contains("777"), "{other}");
    for row in other["rows"].as_array().into_iter().flatten() {
        assert_eq!((&row["sender"], &row["kind"]), (&Value::Null, &Value::Null));
        assert_eq!(row["about"]["named"], "Hafenwerk GmbH");
    }
    Ok(())
}

#[test]
fn who_lost_a_file_can_neither_confirm_nor_see_its_proposals() -> acloud::Result<()> {
    let mut app = started()?;
    team(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    app.stand_ins().add_group("7", "Team", &[]);
    let body = json!({ "ids": [id], "names": { "invoice": "Rechnung" } });
    let answer = post(&mut app, "/confirmed", &body);
    let after = shelf(&mut app, "");
    let kept = app.run(|| {
        statement(r#"SELECT count(*) FROM "label" WHERE "person" = '2'"#).one::<(i64,)>()
    })?;

    assert!(!matches!(answer, Answer::Data(_)));
    assert!(!after.to_string().contains("Hafenwerk"), "{after}");
    assert_eq!(after["state"]["open"], 0);
    assert_eq!(kept, Some((0,)));
    Ok(())
}

#[test]
fn a_document_of_another_person_cannot_be_changed_by_its_number() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    app.sign_in("2", "Ada");
    let fields = json!({ "sender": "Falsch", "number": "Falsch" });
    post(
        &mut app,
        "/fields",
        &json!({ "ids": [id], "fields": fields }),
    );
    post(&mut app, "/confirmed", &json!({ "ids": [id] }));
    post(
        &mut app,
        "/tags",
        &json!({ "ids": [id], "tag": "Falsch", "on": true }),
    );
    app.sign_in("1", "Bea");

    assert!(!shelf(&mut app, "").to_string().contains("Falsch"));
    Ok(())
}

#[test]
fn a_kind_that_was_only_read_can_be_looked_for() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let read = names(&shelf(&mut app, "?class=invoice"));
    confirm(&mut app, "a.pdf");
    let known = names(&shelf(&mut app, "?class=invoice"));
    learnt(&mut app)?;

    assert!(read.len() > 1, "{read:?}");
    assert_eq!(known, read);
    assert_eq!(names(&shelf(&mut app, "?class=invoice")), read);
    assert!(names(&shelf(&mut app, "?class=offer")).is_empty());
    Ok(())
}
