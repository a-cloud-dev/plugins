use std::time::{Duration, Instant};

use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::{Value, from_str, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;
use pdf as _;

const TYPE: &str = "application/octet-stream";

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

pub fn opened(app: &mut TestApp, name: &str, writable: bool) -> String {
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

    assert_eq!(saved["outcome"], "saved");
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

    assert_eq!(saved["outcome"], "conflict");
    assert_eq!(
        app.stand_ins().file_versions(&file).last(),
        Some(&b"theirs".to_vec())
    );
    Ok(())
}

fn save_end(app: &mut TestApp, file: &str, terms: (&Value, u64), end: &[u8]) -> Value {
    app.stand_ins().attach("Trip.pdf", TYPE, end);
    let (version, kept) = terms;
    props(app.visit(
        Method::Post,
        &format!("/edit/{file}/save"),
        &json!({ "version": version, "kept": kept }),
    ))
}

#[test]
fn only_the_end_is_written_and_what_does_not_fit_asks_for_the_whole_file() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let before = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));

    let saved = save_end(&mut app, &file, (&before["version"], 3), b"END");
    let beyond = save_end(&mut app, &file, (&saved["version"], 99), b"END");
    let stale = save_end(&mut app, &file, (&before["version"], 3), b"OLD");

    let outcomes = [&saved, &beyond, &stale].map(|answer| answer["outcome"].clone());
    assert_eq!(outcomes, ["saved", "whole", "conflict"]);
    assert_eq!(
        app.stand_ins().file_versions(&file).last(),
        Some(&b"firEND".to_vec())
    );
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
    let saved = props(app.visit(
        Method::Post,
        &format!("/edit/{file}/save"),
        &json!({ "version": "1" }),
    ));
    let shown = app.visit(Method::Get, &format!("/edit/{file}"), &json!({}));

    assert!(matches!(shown, Answer::NotFound | Answer::Denied));
    assert_eq!(saved["outcome"], "refused");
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

#[test]
fn a_second_file_is_handed_to_the_open_one() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let picture = app.stand_ins().add_file(None, "Map.PNG", b"map");
    let words = app.stand_ins().add_file(None, "Notes.txt", b"notes");
    app.stand_ins().give_file("1", &picture, false);
    app.stand_ins().give_file("1", &words, false);

    let with = |other: &str| format!("/edit/{file}/with/{other}");
    let shown = app.visit(Method::Get, &with(&picture), &json!({}));
    let refused = app.visit(Method::Get, &with(&words), &json!({}));

    let Answer::Page(screen) = shown else {
        panic!("no page");
    };
    let added = screen.files.iter().find(|shown| shown.key == "added");
    assert!(
        matches!(added.map(|shown| &shown.source), Some(FileSource::File(id)) if *id == picture)
    );
    assert_eq!(props(Answer::Page(screen))["added"]["name"], "Map.PNG");
    assert!(!matches!(refused, Answer::Page(_)));
    Ok(())
}

#[test]
fn a_signature_is_kept_for_its_person_only() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let shown = |app: &mut TestApp| {
        props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})))["signature"].clone()
    };
    let keep = |app: &mut TestApp, drawing: Value| {
        app.visit(Method::Post, "/signature", &json!({ "drawing": drawing }))
    };

    keep(&mut app, json!("first"));
    keep(&mut app, json!("second"));
    let kept = shown(&mut app);
    app.stand_ins().give_file("2", &file, false);
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    app.sign_in("2", "Ben Example");
    let theirs = app.visit(Method::Get, &format!("/edit/{file}"), &json!({}));
    app.sign_in("1", "Ada Example");
    let refused = keep(&mut app, json!("x".repeat(200_001)));
    keep(&mut app, Value::Null);

    assert!(matches!(theirs, Answer::Page(_)));
    assert_eq!(props(theirs)["signature"], Value::Null);
    assert_eq!(kept, "second");
    assert!(matches!(refused, Answer::Invalid(_)));
    assert_eq!(shown(&mut app), Value::Null);
    Ok(())
}

#[test]
fn own_stamps_are_kept_for_their_person_the_newest_eight() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let names = |app: &mut TestApp| -> Vec<String> {
        let shown = props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})));
        let stamps = shown["stamps"].as_array().cloned().unwrap_or_default();
        let name = |stamp: &Value| stamp["name"].as_str().map(str::to_owned);
        stamps.iter().filter_map(name).collect()
    };
    let stamp = |name: &str, picture: &str| json!({ "name": name, "picture": picture, "width": 120, "height": 36 });

    for number in 1..=9 {
        app.visit(
            Method::Post,
            "/stamps",
            &stamp(&format!("Received {number}"), "iVBO"),
        );
    }
    app.visit(Method::Post, "/stamps", &stamp("Received 2", "iVBOnew="));
    let refused = [
        stamp("", "iVBO"),
        stamp("Large", &"x".repeat(120_001)),
        stamp("Odd", "<svg>"),
    ]
    .map(|wrong| app.visit(Method::Post, "/stamps", &wrong));
    app.visit(
        Method::Post,
        "/stamps/forget",
        &json!({ "name": "Received 9" }),
    );
    let mine = names(&mut app);
    app.stand_ins().give_file("2", &file, false);
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    app.sign_in("2", "Ben Example");

    assert!(
        refused
            .iter()
            .all(|answer| matches!(answer, Answer::Invalid(_)))
    );
    assert_eq!(
        mine,
        [2, 8, 7, 6, 5, 4, 3].map(|number| format!("Received {number}"))
    );
    assert!(names(&mut app).is_empty());
    Ok(())
}

#[test]
fn ten_thousand_files_are_searched_within_a_tenth_of_a_second() -> acloud::Result<()> {
    const MOST: Duration = Duration::from_millis(100);
    let mut app = started()?;
    app.run(|| {
        acloud::db::statement(
            r#"WITH digits(n) AS (VALUES (0), (1), (2), (3), (4), (5), (6), (7), (8), (9))
               INSERT INTO "opened" ("person", "file", "name", "seen", "pinned")
               SELECT '1', 'x' || at, 'Report ' || at || '.pdf',
                      now() - at * interval '1 minute', at % 5000 = 0
               FROM (SELECT 1 + a.n + 10 * b.n + 100 * c.n + 1000 * d.n AS at
                     FROM digits a CROSS JOIN digits b
                     CROSS JOIN digits c CROSS JOIN digits d) AS numbers"#,
        )
        .execute()
    })?;
    let folder = app.stand_ins().add_folder(None, "Reports");
    app.stand_ins().give_file("1", &folder, true);
    for number in (1..=100).chain([5_000, 9_999, 10_000]) {
        let name = format!("Report {number}.pdf");
        let file = app.stand_ins().add_file(Some(&folder), &name, b"first");
        app.run(|| {
            acloud::db::statement(r#"UPDATE "opened" SET "file" = $1 WHERE "name" = $2"#)
                .bind(file.clone())
                .bind(name.clone())
                .execute()
        })?;
    }
    let mut timed = |words: &str| {
        let begun = Instant::now();
        let shown = props(app.visit(Method::Get, &format!("/?words={words}"), &json!({})));
        (shown["recent"].clone(), begun.elapsed())
    };

    timed("");
    let (all, listing) = timed("");
    let (found, searching) = timed("REPORT%209999");
    let (none, _) = timed("%25");

    println!("listing {listing:?}, searching {searching:?}");
    assert_eq!(all.as_array().map(Vec::len), Some(100));
    assert_eq!(all[0]["pinned"], true);
    assert_eq!(found[0]["name"], "Report 9999.pdf");
    assert_eq!(none, json!([]));
    assert!(listing < MOST && searching < MOST);
    Ok(())
}

#[test]
fn a_file_from_the_computer_is_kept_in_files_and_listed() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let bring = |app: &mut TestApp, name: &str, folder: Value| {
        app.stand_ins().attach(name, TYPE, b"trip");
        app.visit(Method::Post, "/bring", &json!({ "folder": folder }))
    };

    let unasked = bring(&mut app, "Trip.pdf", Value::Null);
    let kept = props(bring(&mut app, "Trip.pdf", json!(folder)));
    let again = props(bring(&mut app, "Trip.pdf", Value::Null));
    let refused = bring(&mut app, "Trip.exe", Value::Null);
    let start = props(app.visit(Method::Get, "/", &json!({})));

    assert!(!matches!(unasked, Answer::Data(_)));
    assert!(kept.is_string() && again.is_string());
    assert!(!matches!(refused, Answer::Data(_)));
    assert_eq!(start["recent"][0]["name"], "Trip 2.pdf");
    assert_eq!(start["recent"][1]["name"], "Trip.pdf");
    Ok(())
}

#[test]
fn reading_goes_on_where_each_person_stopped() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let page = |app: &mut TestApp| {
        props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})))["page"].clone()
    };
    let stop = |app: &mut TestApp, page: i32| {
        let path = format!("/edit/{file}/place");
        app.visit(Method::Post, &path, &json!({ "page": page }))
    };

    let first = page(&mut app);
    stop(&mut app, 41);
    let refused = stop(&mut app, -1);
    app.visit(Method::Post, &format!("/edit/{file}/seen"), &json!({}));
    let mine = page(&mut app);
    app.stand_ins().give_file("2", &file, false);
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    app.sign_in("2", "Ben Example");

    assert_eq!((first, mine), (json!(0), json!(41)));
    assert!(matches!(refused, Answer::Invalid(_)));
    assert_eq!(page(&mut app), 0);
    Ok(())
}

#[test]
fn a_blank_page_is_a_new_file_in_the_folder_chosen() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let blank = |app: &mut TestApp, folder: Value| {
        let wanted = json!({ "name": "Blank page", "folder": folder });
        app.visit(Method::Post, "/new", &wanted)
    };

    let nowhere = blank(&mut app, Value::Null);
    let first = props(blank(&mut app, json!(folder)));
    let second = props(blank(&mut app, Value::Null));
    let start = props(app.visit(Method::Get, "/", &json!({})));

    let made = app
        .stand_ins()
        .file_versions(first.as_str().unwrap_or_default());
    assert!(matches!(nowhere, Answer::Invalid(_)));
    assert!(
        made.last()
            .is_some_and(|content| content.starts_with(b"%PDF-"))
    );
    assert_ne!(first, second);
    assert_eq!(start["recent"][0]["name"], "Blank page 2.pdf");
    assert_eq!(start["recent"][1]["name"], "Blank page.pdf");
    Ok(())
}

#[test]
fn files_are_combined_in_a_copy_and_the_first_stays_as_it_was() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let file = opened(&mut app, "Trip.pdf", false);

    let copy = props(app.visit(
        Method::Post,
        "/new",
        &json!({ "name": "Combined", "folder": folder, "from": file }),
    ));
    let copy = copy.as_str().unwrap_or_default();

    assert_ne!(copy, file);
    assert_eq!(app.stand_ins().file_versions(copy), [b"first".to_vec()]);
    assert_eq!(app.stand_ins().file_versions(&file), [b"first".to_vec()]);
    Ok(())
}

#[test]
fn the_editor_begins_with_the_tool_of_the_start_page() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let shown = |app: &mut TestApp, asked: &str| {
        let path = format!("/edit/{file}{asked}");
        props(app.visit(Method::Get, &path, &json!({})))["tool"].clone()
    };

    let opened = app.visit(
        Method::Post,
        "/open",
        &json!({ "file": file, "tool": "scan" }),
    );

    assert!(matches!(opened, Answer::Redirect(to) if to == format!("/edit/{file}?tool=scan")));
    assert_eq!(shown(&mut app, "?tool=combine"), "combine");
    assert_eq!(shown(&mut app, "?tool=delete"), Value::Null);
    assert_eq!(shown(&mut app, ""), Value::Null);
    Ok(())
}

#[test]
fn pinned_files_have_a_page_of_their_own() -> acloud::Result<()> {
    let mut app = started()?;
    opened(&mut app, "Costs.pdf", true);
    let file = opened(&mut app, "Trip.pdf", true);
    opened(&mut app, "Trip north.pdf", true);
    app.visit(
        Method::Post,
        &format!("/recent/{file}/pin"),
        &json!({ "pinned": true }),
    );
    let names = |app: &mut TestApp, words: &str| {
        let start = props(app.visit(Method::Get, &format!("/pinned?words={words}"), &json!({})));
        (
            start["pinned"].clone(),
            start["recent"].as_array().map(Vec::len),
        )
    };

    assert_eq!(names(&mut app, ""), (json!(true), Some(1)));
    assert_eq!(names(&mut app, "trip"), (json!(true), Some(1)));
    assert_eq!(names(&mut app, "costs"), (json!(true), Some(0)));
    Ok(())
}
