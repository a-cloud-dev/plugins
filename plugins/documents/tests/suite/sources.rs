use acloud::http::Method;
use acloud::serde_json::json;

use super::world::{
    FAX, LETTER, LOCKED, all_done, folder_with, give, names, settle, shelf, started,
};

#[test]
fn the_files_of_a_folder_and_what_is_in_it_are_read() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Letters");
    let inner = app.stand_ins().add_folder(Some(&folder), "2026");
    app.stand_ins().add_file(Some(&folder), "power.PDF", LETTER);
    app.stand_ins().add_file(Some(&inner), "water.pdf", FAX);
    app.stand_ins()
        .add_file(Some(&inner), "list.txt", b"no document");

    give(&mut app, "1", &folder);
    app.run_workers()?;
    all_done(&mut app)?;
    let shelf = shelf(&mut app, "");

    assert_eq!(
        shelf["state"],
        json!({ "all": 2, "waiting": 0, "unread": 0, "twice": 0, "open": 2, "aside": 0, "due": 0, "away": 0, "looking": false, "ordering": false })
    );
    let mut found = names(&shelf);
    found.sort();
    assert_eq!(found, ["power.PDF", "water.pdf"]);
    assert_eq!(shelf["folders"][1]["name"], "Letters / 2026");
    Ok(())
}

#[test]
fn a_renamed_moved_or_changed_file_stays_the_same_document() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = folder_with(&mut app, &[("power.pdf", LETTER)])?;
    let before = shelf(&mut app, "");
    let file = before["rows"][0]["file"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    app.visit(
        Method::Post,
        "/tags",
        &json!({ "ids": [before["rows"][0]["id"]], "tag": "Home", "on": true }),
    );

    app.stand_ins().write_file(&file, FAX);
    settle(&mut app)?;
    let after = shelf(&mut app, "?words=20815");
    let now = shelf(&mut app, "?words=Süßmilch");

    assert_eq!(names(&after), Vec::<String>::new());
    assert_eq!(now["rows"][0]["id"], before["rows"][0]["id"]);
    assert_eq!(now["rows"][0]["tags"].as_array().map(Vec::len), Some(1));
    assert_ne!(now["rows"][0]["version"], before["rows"][0]["version"]);
    assert!(!folder.is_empty());
    Ok(())
}

#[test]
fn a_file_that_can_be_read_after_all_loses_its_old_reason() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("power.pdf", LOCKED)])?;
    let before = shelf(&mut app, "");
    let file = before["rows"][0]["file"].as_str().unwrap_or_default();

    app.stand_ins().write_file(file, LETTER);
    app.deliver_file_events()?;
    let waiting = shelf(&mut app, "");
    settle(&mut app)?;
    let after = shelf(&mut app, "");

    assert_eq!(before["state"]["unread"], json!(1));
    assert_eq!(waiting["state"]["unread"], json!(0));
    assert_eq!(after["rows"][0]["reason"], json!(null));
    Ok(())
}

#[test]
fn a_deleted_file_and_its_text_are_gone_at_once() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("power.pdf", LETTER), ("water.pdf", LETTER)])?;
    let file = shelf(&mut app, "")["rows"][0]["file"]
        .as_str()
        .unwrap_or_default()
        .to_owned();

    app.stand_ins().remove_file(&file);
    let before_the_event = shelf(&mut app, "");
    app.deliver_file_events()?;
    let left = app.run(|| {
        acloud::db::statement(r#"SELECT count(*), count(DISTINCT "paper") FROM "sheet""#)
            .one::<(i64, i64)>()
    })?;

    assert_eq!(names(&before_the_event).len(), 1);
    assert_eq!(left, Some((2, 1)));
    assert_eq!(shelf(&mut app, "")["state"]["all"], 1);
    Ok(())
}

#[test]
fn a_folder_taken_back_shows_nothing_and_keeps_no_word() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = folder_with(&mut app, &[("power.pdf", LETTER)])?;

    app.stand_ins().take_back_file("1", &folder);
    let at_once = shelf(&mut app, "");
    app.deliver_file_events()?;
    let left = app.run(|| {
        acloud::db::statement(
            r#"SELECT (SELECT count(*) FROM "sheet"), (SELECT count(*) FROM "paper"
                   WHERE "facts" IS NOT NULL OR "traits" IS NOT NULL OR "print" IS NOT NULL)"#,
        )
        .one::<(i64, i64)>()
    })?;

    assert_eq!(names(&at_once), Vec::<String>::new());
    assert_eq!(at_once["folders"], json!([]));
    assert_eq!(left, Some((0, 0)));
    Ok(())
}

#[test]
fn a_folder_around_a_chosen_one_takes_it_in() -> acloud::Result<()> {
    let mut app = started()?;
    let outer = app.stand_ins().add_folder(None, "All");
    let inner = app.stand_ins().add_folder(Some(&outer), "Letters");
    app.stand_ins().add_file(Some(&inner), "power.pdf", LETTER);
    give(&mut app, "1", &inner);
    app.run_workers()?;
    let before = shelf(&mut app, "");

    give(&mut app, "1", &outer);
    app.news_were_missed()?;
    let after = shelf(&mut app, "");

    assert_eq!(after["rows"][0]["id"], before["rows"][0]["id"]);
    let roots = after["folders"].as_array().cloned().unwrap_or_default();
    assert_eq!(
        roots.iter().filter(|folder| folder["root"] == true).count(),
        1
    );
    assert_eq!(roots.len(), 2);
    Ok(())
}
