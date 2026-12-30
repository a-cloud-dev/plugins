use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use whiteboard as _;

pub const TYPE: &str = "application/octet-stream";
pub const PNG: &[u8] = b"\x89PNG\r\n\x1a\n0123456789";

pub fn started() -> acloud::Result<TestApp> {
    TestApp::start(env!("CARGO_MANIFEST_DIR"))
}

pub fn props(answer: Answer) -> Value {
    match answer {
        Answer::Page(screen) => from_str(&screen.props).unwrap_or_default(),
        Answer::Data(data) => from_str(&data).unwrap_or_default(),
        other => panic!("not a page: {other:?}"),
    }
}

pub fn shown(app: &mut TestApp, file: &str) -> Answer {
    app.visit(Method::Get, &format!("/edit/{file}"), &json!({}))
}

pub fn opened(app: &mut TestApp, name: &str) -> String {
    let file = app.stand_ins().add_file(None, name, b"first");
    app.stand_ins().give_file("1", &file, true);
    app.visit(Method::Post, "/open", &json!({ "file": file }));
    file
}

pub fn save(app: &mut TestApp, file: &str, terms: &Value, content: &[u8]) -> Answer {
    app.stand_ins().attach("board.excalidraw", TYPE, content);
    app.visit(Method::Post, &format!("/edit/{file}/save"), terms)
}

pub fn keep_picture(app: &mut TestApp, file: &str, key: &str, content: &[u8]) -> Answer {
    app.stand_ins().attach("picture", TYPE, content);
    let path = format!("/edit/{file}/pictures");
    app.visit(Method::Post, &path, &json!({ "key": key }))
}

fn newest(app: &mut TestApp, file: &str) -> Vec<u8> {
    let versions = app.stand_ins().file_versions(file);
    versions.last().cloned().unwrap_or_default()
}

#[test]
fn an_opened_board_is_shown_and_listed() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");

    let editor = shown(&mut app, &file);
    let start = props(app.visit(Method::Get, "/", &json!({})));

    let Answer::Page(screen) = editor else {
        panic!("no page");
    };
    assert!(matches!(&screen.files[0].source, FileSource::File(id) if *id == file));
    let shown = props(Answer::Page(screen));
    assert_eq!(shown["name"], "Fair.excalidraw");
    assert_eq!(shown["me"], "1");
    assert_eq!(start["recent"][0]["name"], "Fair.excalidraw");
    Ok(())
}

#[test]
fn a_change_of_somebody_else_is_never_overwritten() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let before = props(shown(&mut app, &file))["version"].clone();
    let whole = json!({ "version": before, "kept": null, "pictures": [], "missing": [] });

    let saved = props(save(&mut app, &file, &whole, b"second"));
    app.stand_ins().write_file(&file, b"theirs");
    let after = json!({ "version": saved["version"], "kept": null, "pictures": [], "missing": [] });
    let refused = props(save(&mut app, &file, &after, b"mine"));

    assert_eq!(saved["outcome"], "saved");
    assert_ne!(saved["version"], before);
    assert_eq!(refused["outcome"], "conflict");
    assert_eq!(newest(&mut app, &file), b"theirs");
    Ok(())
}

#[test]
fn only_the_end_is_written_and_what_does_not_fit_asks_for_the_whole_board() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let version = props(shown(&mut app, &file))["version"].clone();
    let end = |version: &Value, kept: u64| json!({ "version": version, "kept": kept, "pictures": [], "missing": [] });

    let saved = props(save(&mut app, &file, &end(&version, 3), b"END"));
    let beyond = props(save(&mut app, &file, &end(&saved["version"], 99), b"END"));

    assert_eq!(saved["outcome"], "saved");
    assert_eq!(beyond["outcome"], "whole");
    assert_eq!(newest(&mut app, &file), b"firEND");
    Ok(())
}

#[test]
fn a_new_board_is_an_empty_file_in_the_chosen_folder_and_the_place_is_remembered()
-> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Boards");
    app.stand_ins().give_file("1", &folder, true);
    let new = |app: &mut TestApp, folder: Value| {
        let wanted = json!({ "name": "Whiteboard", "folder": folder });
        app.visit(Method::Post, "/new", &wanted)
    };

    let unasked = new(&mut app, Value::Null);
    let first = props(new(&mut app, json!(folder)));
    let second = props(new(&mut app, Value::Null));
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert!(!matches!(unasked, Answer::Data(_)));
    assert!(first.is_string() && second.is_string());
    assert_eq!(start["recent"][0]["name"], "Whiteboard 2.excalidraw");
    let content = newest(&mut app, first.as_str().unwrap_or_default());
    let board: Value = from_str(&String::from_utf8_lossy(&content)).unwrap_or_default();
    assert_eq!(board["type"], "excalidraw");
    assert_eq!(board["elements"], json!([]));
    Ok(())
}

#[test]
fn a_board_from_the_computer_is_kept_in_files_and_nothing_else_is() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Boards");
    app.stand_ins().give_file("1", &folder, true);
    let bring = |app: &mut TestApp, name: &str| {
        app.stand_ins().attach(name, TYPE, b"{}");
        app.visit(Method::Post, "/bring", &json!({ "folder": folder }))
    };

    let kept = bring(&mut app, "Fair.excalidraw");
    let refused = bring(&mut app, "Fair.exe");

    assert!(matches!(kept, Answer::Data(_)));
    assert!(!matches!(refused, Answer::Data(_)));
    Ok(())
}

fn aged(app: &mut TestApp, sql: &'static str) -> acloud::Result<()> {
    app.run(|| acloud::db::statement(sql).execute())?;
    app.run_job("tidy", "")
}

#[test]
fn a_picture_is_kept_until_it_is_in_the_file() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let pictures = |app: &mut TestApp| props(shown(app, &file))["pictures"].clone();
    let written = |app: &mut TestApp, inside: Value, missing: Value| {
        let version = props(shown(app, &file))["version"].clone();
        let terms =
            json!({ "version": version, "kept": null, "pictures": inside, "missing": missing });
        props(save(app, &file, &terms, b"new"))["outcome"].clone()
    };
    let sent_long_ago = r#"UPDATE "picture" SET "sent_at" = now() - interval '40 days'"#;
    let spare_long_ago = r#"UPDATE "picture" SET "spare_at" = "spare_at" - interval '4 days'"#;

    keep_picture(&mut app, &file, "abc1", PNG);
    keep_picture(&mut app, &file, "abc1", PNG);
    aged(&mut app, sent_long_ago)?;
    let unsaved = pictures(&mut app);
    let first = written(&mut app, json!([]), json!(["abc1"]));
    aged(&mut app, spare_long_ago)?;
    let missing = pictures(&mut app);
    let second = written(&mut app, json!(["abc1"]), json!([]));
    app.run_job("tidy", "")?;
    let just_saved = pictures(&mut app);
    aged(&mut app, spare_long_ago)?;

    assert_eq!((first, second), (json!("saved"), json!("saved")));
    assert_eq!(unsaved, json!(["abc1"]));
    assert_eq!(missing, json!(["abc1"]));
    assert_eq!(just_saved, json!(["abc1"]));
    assert_eq!(pictures(&mut app), json!([]));
    Ok(())
}

#[test]
fn a_picture_nobody_used_goes_after_some_weeks() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    keep_picture(&mut app, &file, "old", PNG);
    app.run(|| {
        acloud::db::statement(r#"UPDATE "picture" SET "sent_at" = now() - interval '40 days'"#)
            .execute()
    })?;
    keep_picture(&mut app, &file, "new", PNG);

    let version = props(shown(&mut app, &file))["version"].clone();
    let terms = json!({ "version": version, "kept": null, "pictures": [], "missing": [] });
    save(&mut app, &file, &terms, b"new");
    aged(
        &mut app,
        r#"UPDATE "picture" SET "spare_at" = "spare_at" - interval '4 days'"#,
    )?;

    assert_eq!(props(shown(&mut app, &file))["pictures"], json!(["new"]));
    Ok(())
}

#[test]
fn what_is_no_picture_is_refused() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let refused = [
        keep_picture(&mut app, &file, "a", b"<svg onload=alert(1)>"),
        keep_picture(&mut app, &file, "a", b"GIF89a0123456789"),
        keep_picture(&mut app, &file, "a", b""),
        keep_picture(&mut app, &file, "", PNG),
        keep_picture(&mut app, &file, "../a", PNG),
        keep_picture(&mut app, &file, &"a".repeat(41), PNG),
    ];

    for answer in refused {
        assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
    }
    assert_eq!(props(shown(&mut app, &file))["pictures"], json!([]));
    Ok(())
}

#[test]
fn boards_are_pinned_searched_and_forgotten() -> acloud::Result<()> {
    let mut app = started()?;
    let fair = opened(&mut app, "Fair 100%.excalidraw");
    let trip = opened(&mut app, "Trip.excalidraw");
    let names = |app: &mut TestApp, address: &str| {
        let recent = props(app.visit(Method::Get, address, &json!({})))["recent"].clone();
        let recent = recent.as_array().cloned().unwrap_or_default();
        recent
            .iter()
            .map(|one| one["file"].as_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
    };

    app.visit(
        Method::Post,
        &format!("/recent/{fair}/pin"),
        &json!({ "pinned": true }),
    );
    let pinned = names(&mut app, "/pinned");
    let found = names(&mut app, "/?words=TRIP");
    let percent = names(&mut app, "/?words=0%25");
    app.visit(Method::Delete, &format!("/recent/{fair}"), &json!({}));

    assert_eq!(pinned, [fair.as_str()]);
    assert_eq!(found, [trip.as_str()]);
    assert_eq!(percent, [fair.as_str()]);
    assert_eq!(names(&mut app, "/"), [trip.as_str()]);
    Ok(())
}

#[test]
fn a_picture_of_a_board_goes_only_where_somebody_may_write() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let folder = app.stand_ins().add_folder(None, "Pictures");
    let hidden = app.stand_ins().add_file(None, "Secret.excalidraw", b"{}");
    let export = |app: &mut TestApp, file: &str, ending: &str| {
        app.stand_ins().attach("board", TYPE, PNG);
        let wanted = json!({ "name": "Fair", "ending": ending, "folder": folder });
        app.visit(Method::Post, &format!("/edit/{file}/export"), &wanted)
    };

    let closed = export(&mut app, &file, "png");
    app.stand_ins().give_file("1", &folder, true);
    let first = props(export(&mut app, &file, "png"));
    let second = props(export(&mut app, &file, "png"));

    assert!(!matches!(closed, Answer::Data(_)));
    assert_eq!((first, second), (json!("Fair.png"), json!("Fair 2.png")));
    assert!(!matches!(export(&mut app, &file, "exe"), Answer::Data(_)));
    assert!(!matches!(export(&mut app, &hidden, "png"), Answer::Data(_)));
    Ok(())
}
