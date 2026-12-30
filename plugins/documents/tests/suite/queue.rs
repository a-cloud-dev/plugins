use acloud::serde_json::json;

use super::world::{
    EMPTY, FAX, KEPT, LETTER, LOCKED, MIXED, folder_with, give, names, shelf, started,
};

#[test]
fn written_and_scanned_pages_are_found_by_a_word_with_its_passage() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("both.pdf", MIXED), ("written.pdf", LETTER)])?;

    let scanned = shelf(&mut app, "?words=ubersee");
    let written = shelf(&mut app, "?words=20815");

    assert_eq!(names(&scanned), ["both.pdf"]);
    assert_eq!(scanned["rows"][0]["passage"]["word"], "Übersee");
    assert_eq!(scanned["rows"][0]["passage"]["page"], 2);
    assert_eq!(names(&written), ["written.pdf"]);
    Ok(())
}

#[test]
fn a_large_scan_in_colour_kept_without_loss_is_read() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("kept.pdf", KEPT)])?;

    let scanned = shelf(&mut app, "?words=ubersee");

    assert_eq!(names(&scanned), ["kept.pdf"]);
    assert_eq!(scanned["rows"][0]["reason"], json!(null));
    Ok(())
}

#[test]
fn what_cannot_be_read_says_why_and_does_not_stop_the_others() -> acloud::Result<()> {
    let mut app = started()?;
    let files = [
        ("a-locked.pdf", LOCKED),
        ("b-broken.pdf", b"%PDF-1.7 nothing" as &[u8]),
        ("c-nothing.pdf", b""),
        ("d-empty.pdf", EMPTY),
        ("e-good.pdf", LETTER),
    ];
    folder_with(&mut app, &files)?;

    let all = shelf(&mut app, "?order=name");
    let unread = shelf(&mut app, "?order=name&show=unread");

    let rows = all["rows"].as_array().cloned().unwrap_or_default();
    let states: Vec<_> = rows
        .iter()
        .map(|row| [row["state"].clone(), row["reason"].clone()])
        .collect();
    assert_eq!(
        json!(states),
        json!([
            ["failed", "locked"],
            ["failed", "damaged"],
            ["failed", "damaged"],
            ["done", null],
            ["done", null]
        ])
    );
    assert_eq!(names(&unread).len(), 3);
    assert_eq!(all["state"]["unread"], 3);
    Ok(())
}

#[test]
fn a_paper_that_stopped_the_server_three_times_is_set_aside() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("bad.pdf", LETTER), ("good.pdf", LETTER)])?;
    let stopped = |state: &'static str, pages: i64| {
        move || {
            acloud::db::statement(
                r#"UPDATE "paper" SET "state" = $1, "pages" = $2, "tries" = 3, "due" = "changed"
                   WHERE "name" = 'bad.pdf'"#,
            )
            .bind(state.to_owned())
            .bind(pages)
            .execute()
        }
    };

    app.run(stopped("reading", 0))?;
    app.news_were_missed()?;
    let whole = shelf(&mut app, "?order=name");
    app.run(|| acloud::db::statement(r#"DELETE FROM "sheet" WHERE "number" = 1"#).execute())?;
    app.run(stopped("reading", 2))?;
    app.news_were_missed()?;
    let page = shelf(&mut app, "?order=name");

    assert_eq!(whole["rows"][0]["reason"], "stopped");
    assert_eq!(whole["rows"][1]["state"], "done");
    assert_eq!(page["rows"][0]["state"], "done");
    assert_eq!(page["rows"][0]["reason"], "pages");
    Ok(())
}

#[test]
fn no_picture_of_a_page_stays_and_no_text_is_logged() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(
        &mut app,
        &[("secret name.pdf", FAX), ("locked name.pdf", LOCKED)],
    )?;

    let kept = app.run(|| {
        acloud::db::statement(r#"SELECT count(*) FROM "paper" WHERE "picture" IS NOT NULL"#)
            .one::<(i64,)>()
    })?;

    assert_eq!(kept, Some((0,)));
    let log = app.log().join("\n");
    for word in ["name.pdf", "Süßmilch", "Übersee"] {
        assert!(!log.contains(word), "{log}");
    }
    Ok(())
}

#[test]
fn what_a_restart_cut_off_goes_on_at_once() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Letters");
    let file = app.stand_ins().add_file(Some(&folder), "cut.pdf", LETTER);
    give(&mut app, "1", &folder);
    app.run(|| {
        let version = acloud::files::get(&file)?.version;
        let later = acloud::Timestamp::now().plus(std::time::Duration::from_secs(300));
        acloud::db::statement(
            r#"INSERT INTO "paper" ("file", "version", "name", "folded", "size", "changed",
                                    "state", "turn", "due", "tries", "pages", "told")
               VALUES ($1, $3, 'cut.pdf', 'cut.pdf', 1, $2, 'reading', 0, $2, 1, 0, 0)"#,
        )
        .bind(file.clone())
        .bind(later)
        .bind(version)
        .execute()
    })?;

    app.run_workers()?;

    let state =
        app.run(|| acloud::db::statement(r#"SELECT "state" FROM "paper""#).one::<(String,)>())?;
    assert_eq!(state, Some(("done".to_owned(),)));
    Ok(())
}
