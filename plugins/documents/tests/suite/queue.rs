use acloud::serde_json::json;

use super::world::{EMPTY, FAX, KEPT, LETTER, LOCKED, MIXED, folder_with, names, shelf, started};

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
