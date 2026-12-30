use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use crate::files::{PNG, keep_picture, opened, props, save, shown, started};

fn is_hidden(answer: &Answer) -> bool {
    matches!(answer, Answer::NotFound | Answer::Denied)
}

fn every_way(app: &mut TestApp, file: &str) -> Vec<Answer> {
    vec![
        shown(app, file),
        app.visit(Method::Post, "/open", &json!({ "file": file })),
        app.visit(Method::Post, &format!("/edit/{file}/seen"), &json!({})),
        keep_picture(app, file, "abc", PNG),
    ]
}

#[test]
fn who_has_no_right_learns_the_same_as_for_a_board_that_never_was() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Secret.excalidraw");
    keep_picture(&mut app, &file, "pic", PNG);
    app.sign_in("2", "Ben Example");

    let hidden = every_way(&mut app, &file);
    let never = every_way(&mut app, "987654");
    let saved = props(save(
        &mut app,
        &file,
        &json!({ "version": "1", "kept": null }),
        b"mine",
    ));
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert!(hidden.iter().all(is_hidden), "{hidden:?}");
    assert_eq!(format!("{hidden:?}"), format!("{never:?}"));
    assert_eq!(saved, json!({ "version": null, "outcome": "refused" }));
    assert_eq!(start["recent"], json!([]));
    assert_eq!(
        app.stand_ins().file_versions(&file),
        vec![b"first".to_vec()]
    );
    Ok(())
}

#[test]
fn who_may_only_look_sees_the_board_and_changes_nothing() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    keep_picture(&mut app, &file, "pic", PNG);
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    app.stand_ins().give_file("2", &file, false);
    app.sign_in("2", "Ben Example");

    let board = props(shown(&mut app, &file));
    let terms = json!({ "version": board["version"], "kept": null });
    let saved = props(save(&mut app, &file, &terms, b"mine"));
    let picture = keep_picture(&mut app, &file, "other", PNG);

    assert_eq!(board["writable"], false);
    assert_eq!(board["pictures"], json!(["pic"]));
    assert_eq!(saved["outcome"], "refused");
    assert!(matches!(picture, Answer::Denied), "{picture:?}");
    assert_eq!(props(shown(&mut app, &file))["pictures"], json!(["pic"]));
    Ok(())
}

#[test]
fn a_right_taken_back_ends_everything_at_once() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    app.stand_ins().take_back_file("1", &file);

    let answers = every_way(&mut app, &file);

    assert!(answers.iter().all(is_hidden), "{answers:?}");
    Ok(())
}

#[test]
fn other_files_and_folders_are_not_opened() -> acloud::Result<()> {
    let mut app = started()?;
    let photo = app.stand_ins().add_file(None, "photo.png", PNG);
    let folder = app.stand_ins().add_folder(None, "Boards.excalidraw");
    app.stand_ins().give_file("1", &photo, true);
    app.stand_ins().give_file("1", &folder, true);

    for node in [photo, folder] {
        let answer = app.visit(Method::Post, "/open", &json!({ "file": node }));
        assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
    }
    Ok(())
}

#[test]
fn what_is_kept_goes_with_the_file_and_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    let gone = opened(&mut app, "Gone.excalidraw");
    let stays = opened(&mut app, "Stays.excalidraw");
    keep_picture(&mut app, &gone, "pic", PNG);
    let count = |app: &mut TestApp, sql: &'static str| -> acloud::Result<Value> {
        let count: Option<(i64,)> = app.run(|| acloud::db::statement(sql).one())?;
        Ok(json!(count.map(|(count,)| count)))
    };

    app.stand_ins().remove_file(&gone);
    app.deliver_file_events()?;
    let start = props(app.visit(Method::Get, "/", &json!({})));
    let pictures = count(&mut app, r#"SELECT count(*) FROM "picture""#)?;
    app.deliver(platform::PERSON_REMOVED, "1")?;

    assert_eq!(start["recent"].as_array().map(Vec::len), Some(1));
    assert_eq!(start["recent"][0]["file"], json!(stays));
    assert_eq!(pictures, json!(0));
    assert_eq!(
        count(&mut app, r#"SELECT count(*) FROM "opened""#)?,
        json!(0)
    );
    Ok(())
}

#[test]
fn a_picture_from_files_needs_its_own_right_and_is_only_a_picture() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let hill = app.stand_ins().add_file(None, "Hill.JPG", PNG);
    let secret = app.stand_ins().add_file(None, "Secret.jpg", PNG);
    let notes = app.stand_ins().add_file(None, "Notes.txt", b"notes");
    app.stand_ins().give_file("1", &hill, false);
    app.stand_ins().give_file("1", &notes, false);
    let with = |app: &mut TestApp, other: &str| {
        app.visit(
            Method::Get,
            &format!("/edit/{file}/with/{other}"),
            &json!({}),
        )
    };

    let shown = props(with(&mut app, &hill));
    let hidden = with(&mut app, &secret);
    let refused = with(&mut app, &notes);

    assert_eq!(shown["added"], json!({ "file": hill, "name": "Hill.JPG" }));
    assert!(is_hidden(&hidden), "{hidden:?}");
    assert!(matches!(refused, Answer::Invalid(_)), "{refused:?}");
    Ok(())
}
