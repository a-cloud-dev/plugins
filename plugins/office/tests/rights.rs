use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::prelude::*;
use acloud::serde_json::{Value, from_str, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;
use office as _;

#[path = "../../../kit/marked.rs"]
mod marked;

const TYPE: &str = "application/octet-stream";

struct Held {
    app: TestApp,
    folder: String,
    file: String,
}

fn with_a_file_of_ada() -> acloud::Result<Held> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    let folder = app.stand_ins().add_folder(None, "Trips");
    app.stand_ins().give_file("1", &folder, true);
    let file = app
        .stand_ins()
        .add_file(Some(&folder), "Trip.docx", b"first");
    app.visit(Method::Post, "/open", &json!({ "file": file }));
    Ok(Held { app, folder, file })
}

fn recent(app: &mut TestApp) -> Value {
    match app.visit(Method::Get, "/", &json!({})) {
        Answer::Page(screen) => {
            from_str::<Value>(&screen.props).unwrap_or_default()["recent"].take()
        }
        other => json!({ "not a page": format!("{other:?}") }),
    }
}

fn closed(answer: &Answer) -> bool {
    matches!(answer, Answer::NotFound | Answer::Denied)
}

fn everything_with(app: &mut TestApp, file: &str, folder: &str) -> Vec<(String, Answer)> {
    let edit = format!("/edit/{file}");
    [
        (Method::Get, edit.clone(), json!({})),
        (Method::Get, format!("{edit}/now"), json!({})),
        (Method::Post, "/open".into(), json!({ "file": file })),
        (Method::Post, format!("{edit}/seen"), json!({})),
        (
            Method::Post,
            format!("{edit}/save"),
            json!({ "version": "1" }),
        ),
        (
            Method::Post,
            format!("{edit}/copy"),
            json!({ "folder": folder }),
        ),
        (
            Method::Post,
            format!("{edit}/export"),
            json!({ "folder": folder, "extension": "pdf" }),
        ),
        (
            Method::Post,
            "/new".into(),
            json!({ "kind": "document", "folder": folder }),
        ),
        (Method::Post, "/place".into(), json!({ "folder": folder })),
    ]
    .into_iter()
    .map(|(method, path, body)| {
        app.stand_ins().attach("Trip.docx", TYPE, b"mine");
        let answer = app.visit(method, &path, &body);
        (path, answer)
    })
    .collect()
}

#[test]
fn a_stranger_reaches_nothing_by_any_address() -> acloud::Result<()> {
    let Held {
        mut app,
        folder,
        file,
    } = with_a_file_of_ada()?;

    app.sign_in("2", "Ben");
    for (path, answer) in everything_with(&mut app, &file, &folder) {
        assert!(closed(&answer), "{path}: {answer:?}");
    }

    assert_eq!(recent(&mut app), json!([]));
    assert_eq!(
        app.stand_ins().file_versions(&file),
        vec![b"first".to_vec()]
    );
    Ok(())
}

#[test]
fn a_right_taken_back_ends_every_way_to_the_file() -> acloud::Result<()> {
    let Held {
        mut app,
        folder,
        file,
    } = with_a_file_of_ada()?;

    app.stand_ins().take_back_file("1", &file);
    app.stand_ins().take_back_file("1", &folder);
    for (path, answer) in everything_with(&mut app, &file, &folder) {
        assert!(closed(&answer), "{path}: {answer:?}");
    }

    assert_eq!(
        app.stand_ins().file_versions(&file),
        vec![b"first".to_vec()]
    );
    Ok(())
}

#[test]
fn nobody_changes_the_list_of_someone_else() -> acloud::Result<()> {
    let Held { mut app, file, .. } = with_a_file_of_ada()?;

    app.sign_in("2", "Ben");
    app.visit(
        Method::Post,
        &format!("/recent/{file}/pin"),
        &json!({ "pinned": true }),
    );
    app.visit(Method::Delete, &format!("/recent/{file}"), &json!({}));
    let of_ben = recent(&mut app);
    app.sign_in("1", "Ada");
    let of_ada = recent(&mut app);

    assert_eq!(of_ben, json!([]));
    assert_eq!(of_ada[0]["file"], file.as_str());
    assert_eq!(of_ada[0]["pinned"], false);
    Ok(())
}

#[test]
fn a_removed_person_leaves_nothing_behind() -> acloud::Result<()> {
    let Held { mut app, .. } = with_a_file_of_ada()?;
    let options = json!({ "kind": "document", "content": "{\"switches\":{}}" });
    app.visit(Method::Post, "/options", &options);

    app.deliver(platform::PERSON_REMOVED, "1")?;

    assert_eq!(recent(&mut app), json!([]));
    let kept = app.run(|| {
        let opened = office::Opened::query().all()?.len();
        let places = office::Place::query().all()?.len();
        Ok((opened, places, office::Options::query().all()?.len()))
    })?;
    assert_eq!(kept, (0, 0, 0));
    Ok(())
}

#[test]
fn who_may_only_read_gets_a_copy_but_never_writes_the_file() -> acloud::Result<()> {
    let Held { mut app, file, .. } = with_a_file_of_ada()?;
    app.sign_in("2", "Ben");
    let own = app.stand_ins().add_folder(None, "Of Ben");
    app.stand_ins().set_owner(&own, "2");
    app.stand_ins().give_file("2", &own, true);
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    app.stand_ins().give_file("2", &file, false);

    let answers = everything_with(&mut app, &file, &own);
    let of = |end: &str| answers.iter().find(|(path, _)| path.ends_with(end));

    assert!(of("/save").is_some_and(|(_, answer)| closed(answer)));
    assert!(of("/copy").is_some_and(|(_, answer)| matches!(answer, Answer::Data(_))));
    assert_eq!(
        app.stand_ins().file_versions(&file),
        vec![b"first".to_vec()]
    );
    Ok(())
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    marked::all_marked_rows_go(&mut app, ["2", "3"], &marked::Apart::default(), |app| {
        let heard = app.deliver(platform::PERSON_REMOVED, "2");
        heard.expect("it is heard");
    })?;
    Ok(())
}
