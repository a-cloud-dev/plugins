use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, from_str, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;
use pdf as _;

const TYPE: &str = "application/octet-stream";

fn started() -> acloud::Result<TestApp> {
    TestApp::start(env!("CARGO_MANIFEST_DIR"))
}

fn props(answer: Answer) -> Value {
    match answer {
        Answer::Page(screen) => from_str(&screen.props).unwrap_or_default(),
        Answer::Data(data) => from_str(&data).unwrap_or_default(),
        other => panic!("not a page: {other:?}"),
    }
}

fn opened(app: &mut TestApp, name: &str, writable: bool) -> String {
    let file = app.stand_ins().add_file(None, name, b"first");
    app.stand_ins().give_file("1", &file, writable);
    app.visit(Method::Post, "/open", &json!({ "file": file }));
    file
}

#[test]
fn an_opened_file_is_shown_and_listed() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);

    let editor = app.visit(Method::Get, &format!("/edit/{file}"), &json!({}));
    let start = props(app.visit(Method::Get, "/", &json!({})));

    let Answer::Page(screen) = editor else {
        panic!("no page");
    };
    assert!(matches!(&screen.files[0].source, FileSource::File(id) if *id == file));
    assert_eq!(props(Answer::Page(screen))["name"], "Trip.pdf");
    assert_eq!(start["recent"][0]["name"], "Trip.pdf");
    Ok(())
}

#[test]
fn saving_keeps_the_new_content_and_its_version() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let before = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));

    app.stand_ins().attach("Trip.pdf", TYPE, b"second");
    let saved = props(app.visit(
        Method::Post,
        &format!("/edit/{file}/save"),
        &json!({ "version": before["version"] }),
    ));

    assert_eq!(saved["conflict"], false);
    assert_ne!(saved["version"], before["version"]);
    assert_eq!(
        app.stand_ins().file_versions(&file).last(),
        Some(&b"second".to_vec())
    );
    Ok(())
}

#[test]
fn a_file_changed_by_someone_else_is_never_overwritten() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let before = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));
    app.stand_ins().write_file(&file, b"theirs");

    app.stand_ins().attach("Trip.pdf", TYPE, b"mine");
    let saved = props(app.visit(
        Method::Post,
        &format!("/edit/{file}/save"),
        &json!({ "version": before["version"] }),
    ));

    assert_eq!(saved["conflict"], true);
    assert_eq!(
        app.stand_ins().file_versions(&file).last(),
        Some(&b"theirs".to_vec())
    );
    Ok(())
}

#[test]
fn the_copy_of_a_conflict_gets_a_free_name() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Trip.pdf", b"theirs");

    app.stand_ins().attach("Trip.pdf", TYPE, b"mine");
    let copy = props(app.visit(
        Method::Post,
        &format!("/edit/{file}/copy"),
        &json!({ "folder": folder }),
    ));
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert!(copy.is_string());
    assert_eq!(start["recent"][0]["name"], "Trip 2.pdf");
    Ok(())
}

#[test]
fn exports_lie_beside_and_are_not_recent_files() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let file = app.stand_ins().add_file(Some(&folder), "Trip.pdf", b"trip");
    let export = |app: &mut TestApp, names: &[&str]| {
        for name in names {
            app.stand_ins().attach(name, TYPE, b"part");
        }
        app.visit(
            Method::Post,
            &format!("/edit/{file}/export"),
            &json!({ "folder": folder, "names": names }),
        )
    };

    let written = props(export(&mut app, &["Trip.pdf", "Trip.pdf", "Trip.docx"]));
    let refused = export(&mut app, &["Trip.exe"]);
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert_eq!(written, json!(["Trip 2.pdf", "Trip 3.pdf", "Trip.docx"]));
    assert!(!matches!(refused, Answer::Data(_)));
    assert_eq!(start["recent"], json!([]));
    Ok(())
}

#[test]
fn a_file_taken_back_can_neither_be_read_nor_written() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    app.stand_ins().take_back_file("1", &file);

    app.stand_ins().attach("Trip.pdf", TYPE, b"mine");
    let saved = app.visit(
        Method::Post,
        &format!("/edit/{file}/save"),
        &json!({ "version": "1" }),
    );
    let shown = app.visit(Method::Get, &format!("/edit/{file}"), &json!({}));

    assert!(matches!(shown, Answer::NotFound | Answer::Denied));
    assert!(matches!(saved, Answer::NotFound | Answer::Denied));
    assert_eq!(
        app.stand_ins().file_versions(&file),
        vec![b"first".to_vec()]
    );
    Ok(())
}

#[test]
fn a_file_given_for_reading_is_not_written() -> acloud::Result<()> {
    let mut app = started()?;
    let file = app.stand_ins().add_file(None, "Plan.pdf", b"first");
    app.stand_ins().set_owner(&file, "2");
    app.stand_ins()
        .share_file(&file, Grantee::User("1".to_owned()), false);
    app.stand_ins().give_file("1", &file, false);

    let shown = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));
    app.stand_ins().attach("Plan.pdf", TYPE, b"mine");
    app.visit(
        Method::Post,
        &format!("/edit/{file}/save"),
        &json!({ "version": shown["version"] }),
    );

    assert_eq!(shown["writable"], false);
    assert_eq!(
        app.stand_ins().file_versions(&file),
        vec![b"first".to_vec()]
    );
    Ok(())
}

#[test]
fn a_removed_file_leaves_the_list() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);

    app.stand_ins().remove_file(&file);
    app.deliver_file_events()?;
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert_eq!(start["recent"], json!([]));
    Ok(())
}

#[test]
fn other_kinds_of_files_are_refused() -> acloud::Result<()> {
    let mut app = started()?;
    let file = app.stand_ins().add_file(None, "photo.png", b"first");
    app.stand_ins().give_file("1", &file, true);

    let answer = app.visit(Method::Post, "/open", &json!({ "file": file }));

    assert!(matches!(answer, Answer::Invalid(_)));
    Ok(())
}
