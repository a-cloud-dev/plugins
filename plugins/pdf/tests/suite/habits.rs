use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use crate::visits::{opened, props, started};

#[path = "../../../../kit/marked.rs"]
mod marked;

fn habits(app: &mut TestApp, file: &str) -> Value {
    props(app.visit(Method::Get, &format!("/edit/{file}"), &json!({})))["habits"].clone()
}

fn keep(app: &mut TestApp, kind: &str, settings: &str) -> Answer {
    let habit = json!({ "kind": kind, "settings": settings });
    app.visit(Method::Post, "/habits", &habit)
}

#[test]
fn the_last_settings_are_kept_for_their_person_only() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Trip.pdf", true);
    let first = habits(&mut app, &file);

    keep(&mut app, "header", r#"{"size":9}"#);
    keep(&mut app, "header", r#"{"size":12}"#);
    keep(&mut app, "watermark", r#"{"text":"DRAFT"}"#);
    let sets = r#"[{"name":"Letters","how":{"size":12}}]"#;
    keep(&mut app, "headerSets", sets);
    let refused = [
        keep(&mut app, "colour", "{}"),
        keep(&mut app, "header", ""),
        keep(&mut app, "header", &"x".repeat(100_001)),
    ];
    let mine = habits(&mut app, &file);
    app.stand_ins().give_file("2", &file, false);
    app.stand_ins()
        .share_file(&file, Grantee::User("2".to_owned()), false);
    app.sign_in("2", "Ben Example");

    assert_eq!(first, json!({}));
    assert!(
        refused
            .iter()
            .all(|answer| matches!(answer, Answer::Invalid(_)))
    );
    assert_eq!(
        mine,
        json!({ "header": r#"{"size":12}"#, "headerSets": sets, "watermark": r#"{"text":"DRAFT"}"# })
    );
    assert_eq!(habits(&mut app, &file), json!({}));
    Ok(())
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    marked::all_marked_rows_go(&mut app, ["2", "3"], &marked::Apart::default(), |app| {
        let heard = app.deliver(acloud::events::platform::PERSON_REMOVED, "2");
        heard.expect("it is heard");
    })?;
    Ok(())
}
