use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::files::{PNG, keep_picture, opened, props, shown, started};
use crate::talk::{change, remarks, written};

#[path = "../../../../kit/marked.rs"]
mod marked;

fn filled(app: &mut TestApp, name: &str) -> i64 {
    let file = opened(app, name);
    let words = written(app, &file, "Is this right?", None);
    let asked = json!({ "question": "What first?", "each": 1, "things": ["a"] });
    app.visit(Method::Post, &format!("/edit/{file}/votings"), &asked);
    let time = json!({ "left": 300, "runs": true });
    app.visit(Method::Put, &format!("/edit/{file}/clock"), &time);
    app.visit(
        Method::Post,
        &format!("/recent/{file}/pin"),
        &json!({ "pinned": true }),
    );
    keep_picture(app, &file, "pic", PNG);
    words
}

fn listed(app: &mut TestApp) -> Vec<Value> {
    let start = props(app.visit(Method::Get, "/", &json!({})));
    start["recent"].as_array().cloned().unwrap_or_default()
}

fn taken_away(app: &mut TestApp, file: &str) -> acloud::Result<()> {
    app.stand_ins().take_back_file("1", file);
    app.deliver_file_events().map(drop)
}

fn later(app: &mut TestApp, sql: &'static str) -> acloud::Result<()> {
    app.run(|| acloud::db::statement(sql).execute())?;
    app.run_job("tidy", "")
}

type Counted = Option<(i64, i64, i64, i64, i64)>;

fn count(app: &mut TestApp) -> acloud::Result<Counted> {
    app.run(|| {
        acloud::db::statement(
            r#"SELECT (SELECT count(*) FROM "remark"), (SELECT count(*) FROM "ballot"),
                      (SELECT count(*) FROM "picture"), (SELECT count(*) FROM "opened"),
                      (SELECT count(*) FROM "gone")"#,
        )
        .one()
    })
}

#[test]
fn everything_is_there_again_when_the_file_is_back() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app, "Fair.excalidraw");
    let file = listed(&mut app)[0]["file"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let before = props(shown(&mut app, &file));

    taken_away(&mut app, &file)?;
    later(
        &mut app,
        r#"UPDATE "gone" SET "since" = "since" - interval '390 days'"#,
    )?;
    let hidden = listed(&mut app);
    let refused = shown(&mut app, &file);
    app.stand_ins().give_file("1", &file, true);
    let back = listed(&mut app);
    let after = props(shown(&mut app, &file));
    app.visit(Method::Post, &format!("/edit/{file}/seen"), &json!({}));

    assert_eq!(hidden, Vec::<Value>::new());
    assert!(matches!(refused, Answer::NotFound | Answer::Denied));
    assert_eq!(back[0]["pinned"], json!(true));
    assert!(before["voting"].is_object());
    assert_eq!(after["voting"], before["voting"]);
    for part in ["remarks", "pictures"] {
        assert_eq!(after[part].as_array().map(Vec::len), Some(1), "{part}");
        assert_eq!(after[part], before[part]);
    }
    assert_eq!(count(&mut app)?.map(|counted| counted.4), Some(0));
    Ok(())
}

#[test]
fn a_file_that_changes_or_is_opened_is_no_longer_gone() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let marks = |app: &mut TestApp| count(app).map(|counted| counted.map(|counted| counted.4));

    app.deliver(platform::FILE_REMOVED, &file)?;
    app.deliver(platform::FILE_REMOVED, &file)?;
    let gone = marks(&mut app)?;
    app.stand_ins().write_file(&file, b"new");
    app.deliver_file_events()?;
    let changed = marks(&mut app)?;
    app.deliver(platform::FILE_REMOVED, &file)?;
    app.visit(Method::Post, &format!("/edit/{file}/seen"), &json!({}));

    assert_eq!((gone, changed), (Some(1), Some(0)));
    assert_eq!(marks(&mut app)?, Some(0));
    Ok(())
}

#[test]
fn what_is_kept_goes_long_after_the_file_and_reactions_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app, "Gone.excalidraw");
    let gone = listed(&mut app)[0]["file"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let kept = filled(&mut app, "Stays.excalidraw");
    let heart = json!({ "sign": "👍", "given": true });
    change(&mut app, kept, "/reaction", &heart);

    app.stand_ins().remove_file(&gone);
    app.deliver_file_events()?;
    app.run_job("tidy", "")?;
    let soon = count(&mut app)?;
    later(
        &mut app,
        r#"UPDATE "gone" SET "since" = "since" - interval '401 days'"#,
    )?;
    let late = count(&mut app)?;
    app.deliver(platform::PERSON_REMOVED, "1")?;
    let reactions: Option<(i64,)> =
        app.run(|| acloud::db::statement(r#"SELECT count(*) FROM "reaction""#).one())?;

    assert_eq!(soon, Some((2, 2, 2, 2, 1)));
    assert_eq!(late, Some((1, 1, 1, 1, 0)));
    assert_eq!(count(&mut app)?, Some((1, 1, 1, 0, 0)));
    assert_eq!(reactions, Some((0,)));
    Ok(())
}

#[test]
fn a_file_in_a_given_folder_that_is_there_after_all_loses_nothing() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Boards");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Fair.excalidraw", b"first");
    app.deliver_file_events()?;
    written(&mut app, &file, "One", None);

    app.deliver(platform::FILE_REMOVED, &file)?;
    later(
        &mut app,
        r#"UPDATE "gone" SET "since" = "since" - interval '401 days'"#,
    )?;

    assert_eq!(remarks(&mut app, &file).len(), 1);
    assert_eq!(count(&mut app)?.map(|counted| counted.4), Some(0));
    Ok(())
}

#[test]
fn a_board_in_a_closed_folder_is_hidden_at_once_and_back_with_the_folder() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Boards");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Fair.excalidraw", b"first");
    app.visit(Method::Post, &format!("/edit/{file}/seen"), &json!({}));
    let before = listed(&mut app);

    app.stand_ins().take_back_file("1", &folder);
    let hidden = listed(&mut app);
    app.stand_ins().give_file("1", &folder, true);

    assert_eq!((before.len(), hidden.len()), (1, 0));
    assert_eq!(listed(&mut app), before);
    Ok(())
}

const LONG_AGO: &str = r#"UPDATE "gone" SET "since" = "since" - interval '401 days'"#;

#[test]
fn a_board_somebody_can_still_open_is_kept_after_the_days() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app, "Fair.excalidraw");
    let file = listed(&mut app)[0]["file"].clone();

    app.deliver(platform::FILE_REMOVED, file.as_str().unwrap_or_default())?;
    later(&mut app, LONG_AGO)?;

    assert_eq!(count(&mut app)?, Some((1, 1, 1, 1, 0)));
    Ok(())
}

#[test]
fn the_days_of_a_board_do_not_count_while_its_person_is_switched_off() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app, "Fair.excalidraw");
    let file = listed(&mut app)[0]["file"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let elsewhere = app.stand_ins().add_folder(None, "Elsewhere");
    app.stand_ins().give_file("1", &elsewhere, true);
    app.stand_ins().send_away("1");
    taken_away(&mut app, &file)?;

    later(&mut app, LONG_AGO)?;
    app.run_job("tidy", "")?;

    assert_eq!(count(&mut app)?, Some((1, 1, 1, 1, 1)));
    Ok(())
}

#[test]
fn many_gone_boards_hide_none_that_is_there() -> acloud::Result<()> {
    let mut app = started()?;
    let kept = opened(&mut app, "Kept.excalidraw");
    app.visit(Method::Post, &format!("/edit/{kept}/seen"), &json!({}));
    for nth in 0..40 {
        let file = opened(&mut app, &format!("Marked {nth}.excalidraw"));
        app.visit(Method::Post, &format!("/edit/{file}/seen"), &json!({}));
        app.deliver(platform::FILE_REMOVED, &file)?;
    }
    assert_eq!(listed(&mut app).len(), 41);

    app.run(|| {
        (0..120).try_for_each(|nth| {
            let name = format!("x{nth}");
            for sql in [
                r#"INSERT INTO "gone" ("file", "since") VALUES ($1, now())"#,
                r#"INSERT INTO "opened" ("person", "file", "name", "seen", "pinned")
                   VALUES ('1', $1, $1, now() + interval '1 minute', true)"#,
            ] {
                acloud::db::statement(sql).bind(name.clone()).execute()?;
            }
            Ok(())
        })
    })?;
    assert_eq!(listed(&mut app)[0]["file"], json!(kept));
    Ok(())
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    marked::all_marked_rows_go(&mut app, ["2", "3"], &marked::Apart::default(), |app| {
        let heard = app.deliver(platform::PERSON_REMOVED, "2");
        heard.expect("it is heard");
    })?;
    Ok(())
}

fn night(app: &mut TestApp) -> acloud::Result<()> {
    app.run_job("tidy", "")?;
    while app.run_jobs()? > 0 {}
    Ok(())
}

#[test]
fn a_board_closed_without_a_word_is_noticed_at_night_and_goes_in_time() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app, "Fair.excalidraw");
    let file = listed(&mut app)[0]["file"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    filled(&mut app, "Stays.excalidraw");
    app.stand_ins().take_back_file("1", &file);

    night(&mut app)?;
    assert_eq!(count(&mut app)?, Some((2, 2, 2, 2, 1)));
    night(&mut app)?;
    later(&mut app, LONG_AGO)?;

    assert_eq!(count(&mut app)?, Some((1, 1, 1, 1, 0)));
    Ok(())
}

#[test]
fn a_board_that_came_back_without_a_word_is_no_longer_counted_as_gone() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app, "Fair.excalidraw");
    let file = listed(&mut app)[0]["file"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    app.stand_ins().take_back_file("1", &file);
    night(&mut app)?;
    let marked = count(&mut app)?.map(|counted| counted.4);
    app.stand_ins().give_file("1", &file, true);
    night(&mut app)?;

    assert_eq!(marked, Some(1));
    assert_eq!(count(&mut app)?, Some((1, 1, 1, 1, 0)));
    Ok(())
}
