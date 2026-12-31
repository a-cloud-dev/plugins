use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::order::{post, row, three};
use super::programs::{desk, read, send, upload};
use super::search::{found, offered};
use super::world::{LETTER, folder_with, give, props, settle, shelf, started};

const LABELLED: &[u8] = include_bytes!("../sheets/labelled.pdf");
const WRITTEN: &[u8] = include_bytes!("../sheets/labelled-text.pdf");

pub fn switch(app: &mut TestApp, on: bool, prefix: &str) {
    let wanted = json!({ "on": on, "prefix": prefix, "printed": null });
    app.visit(Method::Put, "/archive", &wanted);
}

fn number(app: &mut TestApp, name: &str, text: &Value) -> Value {
    let path = format!("/documents/{}/archived", row(app, name)["id"]);
    props(post(app, &path, &json!({ "text": text })))
}

fn numbers(app: &mut TestApp, name: &str) -> Value {
    row(app, name)["archived"].clone()
}

fn found_by_number(app: &mut TestApp) {
    for (words, wanted) in [
        ("archiv:12", vec!["fax.pdf"]),
        ("asn:ASN00305", vec!["text.pdf"]),
        ("archive:>12", vec!["text.pdf"]),
        ("archivnummer:1..400", vec!["fax.pdf", "text.pdf"]),
        ("archiv:leer", vec![]),
        ("ASN00012", vec!["fax.pdf"]),
        ("asn00305 apfelgrund", vec!["text.pdf"]),
        ("ASN00013", vec![]),
    ] {
        assert_eq!(found(app, words), wanted, "{words}");
    }
}

#[test]
fn nothing_is_shown_until_it_is_switched_on_and_then_labels_count() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("fax.pdf", LABELLED), ("text.pdf", WRITTEN)])?;
    let before = shelf(&mut app, "");
    let refused = number(&mut app, "fax.pdf", &json!("7"));

    assert_eq!(before["archive"], Value::Null);
    assert_eq!(before["rows"][0]["archived"], Value::Null);
    assert!(refused.as_str().is_some_and(|text| text != "kept"));
    assert_eq!(found(&mut app, "archiv:12"), Vec::<String>::new());
    assert!(!offered(&mut app, "arch", "de").contains(&"archiv:".to_owned()));

    switch(&mut app, true, "asn");
    settle(&mut app)?;
    let after = shelf(&mut app, "");

    assert_eq!(
        after["archive"],
        json!({ "prefix": "ASN", "last": 305, "printed": 0 })
    );
    let held = |number: i64| json!({ "number": number, "label": null });
    assert_eq!(numbers(&mut app, "fax.pdf"), held(12));
    assert_eq!(numbers(&mut app, "text.pdf"), held(305));
    let text = row(&mut app, "text.pdf")["id"].clone();
    let text = app.visit(
        Method::Get,
        &format!("/documents/{text}/text"),
        &json!({ "from": 0 }),
    );
    assert!(
        props(text)["pages"][0]["text"]
            .to_string()
            .contains("Apfelgrund")
    );
    found_by_number(&mut app);
    assert!(offered(&mut app, "arch", "de").contains(&"archiv:".to_owned()));

    switch(&mut app, false, "ASN");
    let off = shelf(&mut app, "");
    assert_eq!(off["archive"], Value::Null);
    assert_eq!(found(&mut app, "archiv:12"), Vec::<String>::new());
    switch(&mut app, true, "ASN");
    assert_eq!(numbers(&mut app, "fax.pdf"), held(12));
    Ok(())
}

#[test]
fn a_number_is_given_once_and_the_next_one_follows() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    switch(&mut app, true, "ASN");
    let next = Value::Null;

    assert_eq!(number(&mut app, "a.pdf", &next), "kept");
    assert_eq!(number(&mut app, "b.pdf", &json!("1")), "taken");
    assert_eq!(number(&mut app, "b.pdf", &json!("asn00007")), "kept");
    for wrong in ["0", "-3", "zwei", "1000000000"] {
        assert_eq!(number(&mut app, "b.pdf", &json!(wrong)), "wrong", "{wrong}");
    }
    assert_eq!(number(&mut app, "c.pdf", &next), "kept");
    assert_eq!(numbers(&mut app, "c.pdf")["number"], 8);
    assert_eq!(number(&mut app, "c.pdf", &json!("999999999")), "kept");
    assert_eq!(number(&mut app, "a.pdf", &next), "taken");
    assert_eq!(number(&mut app, "c.pdf", &json!("")), "kept");
    assert_eq!(shelf(&mut app, "")["archive"]["last"], 7);
    assert_eq!(found(&mut app, "archiv:leer"), ["c.pdf"]);

    let printed = json!({ "on": true, "prefix": "ASN", "printed": 189 });
    app.visit(Method::Put, "/archive", &printed);
    switch(&mut app, true, "ORDNER");
    let archive = shelf(&mut app, "")["archive"].clone();
    assert_eq!(archive["printed"], 189);
    assert_eq!(found(&mut app, "ordner00007"), ["b.pdf"]);
    Ok(())
}

#[test]
fn a_number_taken_off_by_hand_stays_off_and_the_label_is_offered() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = folder_with(&mut app, &[("fax.pdf", LABELLED), ("power.pdf", LETTER)])?;
    switch(&mut app, true, "ASN");
    settle(&mut app)?;
    number(&mut app, "fax.pdf", &json!(""));
    number(&mut app, "power.pdf", &json!("12"));
    app.stand_ins()
        .add_file(Some(&folder), "again.pdf", LABELLED);
    settle(&mut app)?;

    let offered = json!({ "number": null, "label": 12 });
    assert_eq!(numbers(&mut app, "fax.pdf"), offered);
    assert_eq!(numbers(&mut app, "again.pdf"), offered);
    assert_eq!(number(&mut app, "fax.pdf", &json!("12")), "taken");
    Ok(())
}

#[test]
fn numbers_of_one_person_are_nothing_to_another() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Team");
    app.stand_ins().add_file(Some(&folder), "fax.pdf", LABELLED);
    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    give(&mut app, "1", &folder);
    app.run_workers()?;
    settle(&mut app)?;
    switch(&mut app, true, "ASN");
    settle(&mut app)?;
    assert_eq!(numbers(&mut app, "fax.pdf")["number"], 12);
    let mine = row(&mut app, "fax.pdf")["id"].clone();

    app.sign_in("2", "Ada");
    let own = app.stand_ins().add_folder(None, "Own");
    app.stand_ins().add_file(Some(&own), "power.pdf", LETTER);
    app.stand_ins()
        .share_file(&own, Grantee::User("2".to_owned()), false);
    give(&mut app, "2", &own);
    give(&mut app, "2", &folder);
    settle(&mut app)?;
    let all = shelf(&mut app, "");
    assert_eq!(all["archive"], Value::Null);
    assert_eq!(row(&mut app, "fax.pdf")["archived"], Value::Null);

    switch(&mut app, true, "ADA");
    settle(&mut app)?;
    let none = json!({ "number": null, "label": null });
    assert_eq!(numbers(&mut app, "fax.pdf"), none);
    assert_eq!(shelf(&mut app, "")["archive"]["last"], 0);
    let foreign = post(
        &mut app,
        &format!("/documents/{mine}/archived"),
        &json!({ "text": "5" }),
    );
    assert!(!matches!(foreign, acloud::pages::Answer::Data(_)));
    assert_eq!(number(&mut app, "power.pdf", &json!("12")), "kept");

    app.stand_ins().add_group("7", "Team", &[]);
    switch(&mut app, true, "ASN");
    settle(&mut app)?;
    assert_eq!(number(&mut app, "power.pdf", &json!("")), "kept");
    settle(&mut app)?;
    assert_eq!(shelf(&mut app, "")["archive"]["last"], 0);
    assert_eq!(number(&mut app, "power.pdf", &json!("12")), "kept");
    Ok(())
}

#[test]
fn archive_numbers_are_read_set_and_filtered() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let mark = read(&mut app, "documents/?title__icontains=a")["results"][0]["id"].clone();
    let place = format!("documents/{mark}/");
    let set = |number: Value| json!({ "archive_serial_number": number });

    assert_eq!(send(&mut app, ("PATCH", &place), &set(json!(5))).0, 400);
    switch(&mut app, true, "ASN");
    let (status, one) = send(&mut app, ("PATCH", &place), &set(json!(5)));
    assert_eq!((status, &one["archive_serial_number"]), (200, &json!(5)));
    assert_eq!(read(&mut app, "documents/next_asn/"), json!(6));

    let all = read(&mut app, "documents/?ordering=archive_serial_number");
    let other = all["results"].as_array().and_then(|rows| {
        let mut rows = rows.iter().map(|row| row["id"].clone());
        rows.find(|id| *id != mark)
    });
    let place = format!("documents/{}/", other.unwrap_or_default());
    for wrong in [json!(5), json!(0), json!("x")] {
        assert_eq!(send(&mut app, ("PATCH", &place), &set(wrong)).0, 400);
    }
    assert_eq!(send(&mut app, ("PATCH", &place), &set(Value::Null)).0, 200);
    for (query, count) in [
        ("archive_serial_number=5", 1),
        ("archive_serial_number=6", 0),
        ("archive_serial_number__isnull=true", 2),
        ("archive_serial_number__isnull=false", 1),
        ("archive_serial_number__gt=5", 0),
        ("archive_serial_number__gte=5", 1),
        ("archive_serial_number__lt=5", 0),
        ("archive_serial_number__lte=5", 1),
    ] {
        let found = read(&mut app, &format!("documents/?{query}"));
        assert_eq!(found["count"], count, "{query}");
    }

    let folder = app.stand_ins().add_folder(None, "Post");
    app.stand_ins().give_file("1", &folder, true);
    desk(&mut app, &folder);
    settle(&mut app)?;
    let sent = |number| [("archive_serial_number", number)];
    let taken = upload(&mut app, "neu.pdf", LETTER, &sent("5"));
    let kept = upload(&mut app, "neu.pdf", LETTER, &sent("9"));
    assert_eq!((taken.0, kept.0), (400, 200));
    settle(&mut app)?;
    let found = read(&mut app, "documents/?archive_serial_number=9");
    assert_eq!(found["results"][0]["original_file_name"], "neu.pdf");
    Ok(())
}
