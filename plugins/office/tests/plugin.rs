use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, from_str, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;
use office as _;

const TYPE: &str = "application/octet-stream";

fn started() -> acloud::Result<TestApp> {
    TestApp::start(env!("CARGO_MANIFEST_DIR"))
}

fn props(answer: Answer) -> Value {
    match answer {
        Answer::Page(screen) => from_str(&screen.props).unwrap_or_default(),
        Answer::Data(data) => from_str(&data).unwrap_or_default(),
        other => json!({ "not a page": format!("{other:?}") }),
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
    let file = opened(&mut app, "Trip.docx", true);

    let editor = app.visit(Method::Get, &format!("/edit/{file}"), &json!({}));
    let start = props(app.visit(Method::Get, "/", &json!({})));

    let Answer::Page(screen) = editor else {
        panic!("no page");
    };
    assert!(matches!(&screen.files[0].source, FileSource::File(id) if *id == file));
    assert_eq!(props(Answer::Page(screen))["kind"], "document");
    assert_eq!(start["recent"][0]["name"], "Trip.docx");
    Ok(())
}

#[test]
fn a_file_opened_again_knows_the_place_it_was_left_at() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.docx", true);
    let first = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));
    let again = props(app.visit(
        Method::Get,
        &format!("/edit/{file}?at=%5B%22body%22%2C3%5D"),
        &json!({}),
    ));

    assert_eq!(first["at"], "");
    assert_eq!(again["at"], r#"["body",3]"#);
    Ok(())
}

#[test]
fn saving_keeps_the_new_content_and_its_version() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.docx", true);
    let before = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));

    app.stand_ins().attach("Trip.docx", TYPE, b"second");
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
    let file = opened(&mut app, "Trip.docx", true);
    let before = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));
    app.stand_ins().write_file(&file, b"theirs");

    app.stand_ins().attach("Trip.docx", TYPE, b"mine");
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
        .add_file(Some(&folder), "Trip.docx", b"theirs");

    app.stand_ins().attach("Trip.docx", TYPE, b"mine");
    let copy = props(app.visit(
        Method::Post,
        &format!("/edit/{file}/copy"),
        &json!({ "folder": folder }),
    ));
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert!(copy.is_string());
    assert_eq!(start["recent"][0]["name"], "Trip 2.docx");
    assert_eq!(start["folder"]["name"], "Trips");
    Ok(())
}

#[test]
fn a_copy_can_go_on_in_a_format_that_can_be_written() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Budget.ods", b"theirs");
    let copy = |app: &mut TestApp, extension: &str| {
        app.stand_ins().attach("Budget.xlsx", TYPE, b"mine");
        app.visit(
            Method::Post,
            &format!("/edit/{file}/copy"),
            &json!({ "folder": folder, "extension": extension }),
        )
    };

    assert!(props(copy(&mut app, "xlsx")).is_string());
    let start = props(app.visit(Method::Get, "/", &json!({})));
    assert_eq!(start["recent"][0]["name"], "Budget.xlsx");
    let start = props(app.visit(Method::Get, "/", &json!({})));
    copy(&mut app, "exe");
    assert_eq!(props(app.visit(Method::Get, "/", &json!({}))), start);
    Ok(())
}

#[test]
fn an_export_lies_beside_and_is_not_a_recent_file() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Trip.docx", b"trip");
    let export = |app: &mut TestApp, extension: &str| {
        app.stand_ins()
            .attach("Trip.pdf", "application/pdf", b"%PDF");
        app.visit(
            Method::Post,
            &format!("/edit/{file}/export"),
            &json!({ "folder": folder, "extension": extension }),
        )
    };

    let written = props(export(&mut app, "pdf"));
    let refused = export(&mut app, "exe");
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert_eq!(written, "Trip.pdf");
    assert!(!matches!(refused, Answer::Data(_)));
    assert_eq!(start["recent"], json!([]));
    Ok(())
}

#[test]
fn letters_of_a_mail_merge_get_a_name_of_their_own() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Letters");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Invitation.docx", b"one");
    let made = |app: &mut TestApp, name: &str| {
        app.stand_ins().attach("made.docx", TYPE, b"many");
        app.visit(
            Method::Post,
            &format!("/edit/{file}/export"),
            &json!({ "folder": folder, "extension": "docx", "name": name }),
        )
    };

    assert_eq!(
        props(made(&mut app, "Invitation – letters")),
        "Invitation – letters.docx"
    );
    assert_eq!(props(made(&mut app, "  ")), "Invitation 2.docx");
    Ok(())
}

#[test]
fn a_new_file_opens_in_the_chosen_folder() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Letters");
    app.stand_ins().give_file("1", &folder, true);

    for (kind, name) in [
        ("document", "Dokument.docx"),
        ("sheet", "Mappe.xlsx"),
        ("slides", "Präsentation.pptx"),
    ] {
        let made = app.visit(
            Method::Post,
            "/new",
            &json!({ "kind": kind, "folder": folder, "language": "de" }),
        );
        let start = props(app.visit(Method::Get, "/", &json!({})));

        assert!(matches!(made, Answer::Redirect(to) if to.starts_with("/edit/")));
        assert_eq!(start["recent"][0]["name"], name);
    }
    app.visit(
        Method::Post,
        "/new",
        &json!({ "kind": "sheet", "template": "budget", "name": "Monatsbudget", "folder": folder, "language": "de" }),
    );
    let start = props(app.visit(Method::Get, "/", &json!({})));
    assert_eq!(start["recent"][0]["name"], "Monatsbudget.xlsx");
    Ok(())
}

#[test]
fn a_file_taken_back_can_neither_be_read_nor_written() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.docx", true);
    app.stand_ins().take_back_file("1", &file);

    app.stand_ins().attach("Trip.docx", TYPE, b"mine");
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
    let file = app.stand_ins().add_file(None, "Plan.xlsx", b"first");
    app.stand_ins().set_owner(&file, "2");
    app.stand_ins()
        .share_file(&file, Grantee::User("1".to_owned()), false);
    app.stand_ins().give_file("1", &file, false);

    let shown = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));
    app.stand_ins().attach("Plan.xlsx", TYPE, b"mine");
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
    let file = opened(&mut app, "Trip.docx", true);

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

#[test]
fn options_are_kept_for_each_person_and_program() -> acloud::Result<()> {
    let mut app = started()?;
    let letter = opened(&mut app, "Trip.docx", true);
    let slides = opened(&mut app, "Trip.pptx", true);
    let content = r#"{"switches":{"dashes":false}}"#;
    let wanted = json!({ "kind": "document", "content": content });

    app.visit(Method::Post, "/options", &wanted);
    app.visit(Method::Post, "/options", &wanted);
    let refused = app.visit(
        Method::Post,
        "/options",
        &json!({ "kind": "document", "content": "no" }),
    );

    let mut options = |file: &str| {
        props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})))["options"].clone()
    };
    assert_eq!(options(&letter), content);
    assert_eq!(options(&slides), "");
    assert!(!matches!(refused, Answer::Done), "{refused:?}");
    app.sign_in("2", "Ben");
    app.stand_ins()
        .share_file(&letter, Grantee::User("2".into()), true);
    app.stand_ins().give_file("2", &letter, true);
    let other = props(app.visit(Method::Get, &format!("/edit/{letter}"), &json!({})));
    assert_eq!(other["options"], "");
    Ok(())
}

#[test]
fn own_words_are_kept_one_by_one_for_every_program() -> acloud::Result<()> {
    let mut app = started()?;
    let letter = opened(&mut app, "Letter.docx", true);
    let slides = opened(&mut app, "Trip.pptx", true);
    for (word, known) in [("Zimdal", true), ("Blorix", true), ("Zimdal", false)] {
        app.visit(
            Method::Post,
            "/words",
            &json!({ "word": word, "known": known }),
        );
    }
    for word in ["", "zwei Wörter", &"a".repeat(65)] {
        let refused = app.visit(
            Method::Post,
            "/words",
            &json!({ "word": word, "known": true }),
        );
        assert!(!matches!(refused, Answer::Done), "{refused:?}");
    }
    for file in [&letter, &slides] {
        let shown = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));
        assert_eq!(shown["words"], r#"{"words":["Blorix"]}"#);
    }
    Ok(())
}
