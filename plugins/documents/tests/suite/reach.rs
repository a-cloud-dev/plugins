use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::world::{FAX, LETTER, all_done, folder_with, names, settle, shelf, started};

const PDF: &[&str] = &["application/pdf"];

fn agreed(app: &mut TestApp, person: &str, with_shared: bool) -> acloud::Result<()> {
    app.stand_ins().allow_reading(person, PDF, with_shared);
    app.deliver_file_events()?;
    app.run_workers()?;
    all_done(app)
}

fn note(app: &mut TestApp) {
    let id = shelf(app, "")["rows"][0]["id"].clone();
    let fields = json!({ "sender": "Hafenwerk" });
    app.visit(
        Method::Post,
        "/fields",
        &json!({ "ids": [id], "fields": fields }),
    );
}

fn sender(shelf: &Value) -> Option<&str> {
    let sender = shelf["rows"][0]["sender"].as_i64()?;
    let senders = shelf["senders"].as_array()?;
    let one = senders.iter().find(|one| one["id"] == sender)?;
    one["name"].as_str()
}

fn words(app: &mut TestApp) -> acloud::Result<i64> {
    let count =
        app.run(|| acloud::db::statement(r#"SELECT count(*) FROM "sheet""#).one::<(i64,)>())?;
    Ok(count.map_or(0, |(count,)| count))
}

#[test]
fn every_pdf_is_read_once_the_person_agrees() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Anywhere");
    app.stand_ins().add_file(Some(&folder), "power.pdf", LETTER);
    app.stand_ins().add_file(None, "fax.pdf", FAX);
    app.stand_ins().add_file(None, "list.txt", b"no document");
    assert_eq!(shelf(&mut app, "")["reach"], "unasked");
    app.visit(Method::Post, "/reach", &json!({}));
    app.run_workers()?;
    all_done(&mut app)?;
    assert_eq!(names(&shelf(&mut app, "")), Vec::<String>::new());

    agreed(&mut app, "1", false)?;
    let all = shelf(&mut app, "");
    assert_eq!(all["reach"], "on");
    assert_eq!(all["state"]["all"], 2);
    assert_eq!(all["folders"][0]["reach"], true);
    assert_eq!(names(&shelf(&mut app, "?words=20815")), ["power.pdf"]);

    app.stand_ins().add_file(None, "later.pdf", LETTER);
    app.deliver_file_events()?;
    settle(&mut app)?;
    assert_eq!(shelf(&mut app, "")["state"]["all"], 3);
    Ok(())
}

#[test]
fn what_is_taken_back_leaves_no_word_and_comes_back_with_its_notes() -> acloud::Result<()> {
    let mut app = started()?;
    app.stand_ins().add_file(None, "power.pdf", LETTER);
    agreed(&mut app, "1", false)?;
    note(&mut app);
    assert_eq!(sender(&shelf(&mut app, "")), Some("Hafenwerk"));

    app.stand_ins().take_back_reading("1");
    let at_once = shelf(&mut app, "");
    assert_eq!(names(&at_once), Vec::<String>::new());
    assert_eq!(at_once["state"]["all"], 0);
    app.deliver_file_events()?;
    all_done(&mut app)?;
    assert_eq!(words(&mut app)?, 0);

    agreed(&mut app, "1", false)?;
    let back = shelf(&mut app, "?words=20815");
    assert_eq!(names(&back), ["power.pdf"]);
    assert_eq!(sender(&back), Some("Hafenwerk"));
    Ok(())
}

#[test]
fn a_file_that_goes_away_leaves_no_word() -> acloud::Result<()> {
    let mut app = started()?;
    let file = app.stand_ins().add_file(None, "power.pdf", LETTER);
    agreed(&mut app, "1", false)?;
    assert!(words(&mut app)? > 0);
    app.stand_ins().remove_file(&file);
    assert_eq!(names(&shelf(&mut app, "")), Vec::<String>::new());
    app.deliver_file_events()?;
    settle(&mut app)?;
    assert_eq!(shelf(&mut app, "")["state"]["all"], 0);
    assert_eq!(words(&mut app)?, 0);
    Ok(())
}

#[test]
fn a_pdf_in_a_chosen_folder_is_there_once_and_stays_when_the_folder_goes() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("power.pdf", LETTER)])?;
    note(&mut app);
    agreed(&mut app, "1", false)?;
    let both = shelf(&mut app, "");
    assert_eq!(both["state"]["all"], 1);
    let folders = both["folders"].as_array().cloned().unwrap_or_default();
    let chosen = folders.iter().find(|folder| folder["reach"] == false);
    let source = chosen.map(|folder| folder["source"].clone());
    let place = chosen.map(|folder| folder["id"].clone());
    let query = format!("?place={}", place.unwrap_or_default());
    assert_eq!(names(&shelf(&mut app, &query)), ["power.pdf"]);

    let path = format!("/folders/{}", source.unwrap_or_default());
    app.visit(Method::Delete, &path, &json!({}));
    all_done(&mut app)?;
    settle(&mut app)?;
    let after = shelf(&mut app, "?words=20815");
    assert_eq!(names(&after), ["power.pdf"]);
    assert_eq!(sender(&after), Some("Hafenwerk"));
    Ok(())
}

#[test]
fn what_is_no_longer_shared_is_not_even_counted() -> acloud::Result<()> {
    let mut app = started()?;
    app.stand_ins().add_file(None, "own.pdf", LETTER);
    let shared = app.stand_ins().add_file(None, "shared.pdf", FAX);
    app.stand_ins().set_owner(&shared, "9");
    app.stand_ins()
        .share_file(&shared, Grantee::User("1".to_owned()), false);
    agreed(&mut app, "1", true)?;
    assert_eq!(shelf(&mut app, "")["state"]["all"], 2);

    app.sign_in("2", "Ada");
    let other = shelf(&mut app, "?words=Süßmilch");
    assert_eq!(names(&other), Vec::<String>::new());
    assert_eq!(other["state"]["all"], 0);
    assert_eq!(other["reach"], "unasked");

    app.sign_in("1", "Rosa");
    app.stand_ins().allow_reading("1", PDF, false);
    app.run(|| {
        acloud::db::statement(r#"UPDATE "place" SET "checked" = $1, "asked" = NULL"#)
            .bind(acloud::Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    let after = shelf(&mut app, "");
    assert_eq!(names(&after), ["own.pdf"]);
    assert_eq!(after["state"]["all"], 1);
    Ok(())
}
