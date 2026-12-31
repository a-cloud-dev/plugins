use acloud::db::statement;
use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use office as _;

const ALL: &str = r#"SELECT (SELECT count(*) FROM "opened"), (SELECT count(*) FROM "place")"#;

fn listed(app: &mut TestApp) -> Value {
    match app.visit(Method::Get, "/", &json!({})) {
        Answer::Page(screen) => {
            from_str::<Value>(&screen.props).unwrap_or_default()["recent"].take()
        }
        other => json!({ "not a page": format!("{other:?}") }),
    }
}

fn with_a_pinned_file() -> acloud::Result<(TestApp, String, String)> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Trip.docx", b"first");
    app.visit(Method::Post, "/open", &json!({ "file": file }));
    let pin = json!({ "pinned": true });
    app.visit(Method::Post, &format!("/recent/{file}/pin"), &pin);
    app.run(|| {
        statement(r#"INSERT INTO "place" ("person", "folder") VALUES ('1', $1)"#)
            .bind(folder.clone())
            .execute()
    })?;
    Ok((app, folder, file))
}

fn other_file(app: &mut TestApp) -> String {
    let file = app.stand_ins().add_file(None, "Other.docx", b"first");
    app.stand_ins().give_file("1", &file, true);
    app.visit(Method::Post, "/open", &json!({ "file": file }));
    file
}

fn night(app: &mut TestApp) -> acloud::Result<()> {
    app.run_job("tidy", "")?;
    while app.run_jobs()? > 0 {}
    Ok(())
}

fn night_after(app: &mut TestApp, days: i32) -> acloud::Result<Option<(i64, i64)>> {
    for sql in [
        r#"UPDATE "opened" SET "lost" = now() - $1 * interval '1 day' WHERE "lost" IS NOT NULL"#,
        r#"UPDATE "place" SET "lost" = now() - $1 * interval '1 day' WHERE "lost" IS NOT NULL"#,
    ] {
        app.run(|| statement(sql).bind(days).execute())?;
    }
    night(app)?;
    app.run(|| statement(ALL).one())
}

#[test]
fn a_file_or_folder_that_comes_back_is_pinned_as_before() -> acloud::Result<()> {
    let (mut app, folder, file) = with_a_pinned_file()?;
    let before = listed(&mut app);

    app.stand_ins().take_back_file("1", &folder);
    let at_once = listed(&mut app);
    app.deliver(platform::FILE_REMOVED, &file)?;
    app.deliver(platform::FILE_REMOVED, &folder)?;
    let hidden = listed(&mut app);
    app.stand_ins().give_file("1", &folder, true);

    assert_eq!(app.run(|| statement(ALL).one())?, Some((1_i64, 1_i64)));
    assert_eq!(before[0]["pinned"], true);
    assert_eq!(listed(&mut app), before);
    assert_eq!((at_once, hidden), (json!([]), json!([])));
    Ok(())
}

#[test]
fn what_stays_away_is_forgotten_after_thirty_days() -> acloud::Result<()> {
    let (mut app, folder, _) = with_a_pinned_file()?;
    other_file(&mut app);
    app.stand_ins().take_back_file("1", &folder);
    app.deliver(platform::FOLDER_WITHDRAWN, &folder)?;
    night(&mut app)?;

    assert_eq!(night_after(&mut app, 29)?, Some((2, 1)));
    assert_eq!(night_after(&mut app, 31)?, Some((1, 0)));
    Ok(())
}

#[test]
fn a_file_closed_without_a_word_is_noticed_at_night() -> acloud::Result<()> {
    let (mut app, folder, _) = with_a_pinned_file()?;
    other_file(&mut app);
    app.stand_ins().take_back_file("1", &folder);

    assert_eq!(night_after(&mut app, 90)?, Some((2, 1)));
    assert_eq!(night_after(&mut app, 31)?, Some((1, 0)));
    Ok(())
}

#[test]
fn what_is_back_before_the_night_is_kept() -> acloud::Result<()> {
    let (mut app, folder, _) = with_a_pinned_file()?;
    app.stand_ins().take_back_file("1", &folder);
    app.deliver(platform::FOLDER_WITHDRAWN, &folder)?;
    night(&mut app)?;
    app.stand_ins().give_file("1", &folder, true);

    assert_eq!(night_after(&mut app, 31)?, Some((1, 1)));
    assert_eq!(night_after(&mut app, 31)?, Some((1, 1)));
    Ok(())
}

#[test]
fn the_days_do_not_count_while_an_account_is_switched_off() -> acloud::Result<()> {
    let (mut app, folder, _) = with_a_pinned_file()?;
    app.stand_ins().send_away("1");
    app.stand_ins().take_back_file("1", &folder);
    app.deliver(platform::FOLDER_WITHDRAWN, &folder)?;
    night(&mut app)?;

    assert_eq!(night_after(&mut app, 90)?, Some((1, 1)));
    night(&mut app)?;
    app.stand_ins().give_file("1", &folder, true);
    assert_eq!(listed(&mut app)[0]["pinned"], true);
    Ok(())
}

#[test]
fn a_newly_chosen_folder_begins_without_the_days_of_the_old_one() -> acloud::Result<()> {
    let (mut app, folder, _) = with_a_pinned_file()?;
    app.stand_ins().take_back_file("1", &folder);
    app.deliver(platform::FOLDER_WITHDRAWN, &folder)?;
    let chosen = app.stand_ins().add_folder(None, "New trips");
    app.stand_ins().give_file("1", &chosen, true);

    app.run(|| office_pdf_shared::keep_place(&chosen))?;

    let kept: Option<(String, bool)> =
        app.run(|| statement(r#"SELECT "folder", "lost" IS NULL FROM "place""#).one())?;
    assert_eq!(kept, Some((chosen, true)));
    Ok(())
}
