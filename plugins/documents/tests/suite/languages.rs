use acloud::host::SettingValue;
use acloud::http::Method;
use acloud::serde_json::json;
use acloud::testing::TestApp;

use super::world::{FAX, FRENCH, all_done, folder_with, give, names, props, shelf, started};

fn turn(app: &mut TestApp, language: &str, is_on: bool) {
    app.set_setting(language, SettingValue::Boolean(is_on));
}

fn text(app: &mut TestApp) -> String {
    let id = shelf(app, "")["rows"][0]["id"].to_string();
    let path = format!("/documents/{id}/text");
    props(app.visit(Method::Get, &path, &json!({}))).to_string()
}

#[test]
fn a_scan_is_read_again_when_its_language_is_switched_on() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("paie.pdf", FRENCH)])?;
    let before = text(&mut app);
    assert_eq!(shelf(&mut app, "")["outdated"], json!(null));

    turn(&mut app, "french", true);
    assert_eq!(shelf(&mut app, "")["outdated"]["count"], 1);
    app.visit(Method::Post, "/languages", &json!({}));
    assert_eq!(shelf(&mut app, "")["outdated"], json!(null));
    assert_eq!(names(&shelf(&mut app, "?words=fournil")), ["paie.pdf"]);
    all_done(&mut app)?;

    let after = text(&mut app);
    assert!(!before.contains("Boulanger qualifié"));
    assert!(after.contains("Boulanger qualifié"));
    assert_eq!(shelf(&mut app, "")["outdated"], json!(null));
    Ok(())
}

#[test]
fn a_german_scan_stays_german_beside_other_languages() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("fax.pdf", FAX)])?;
    let alone = text(&mut app);
    turn(&mut app, "french", true);
    turn(&mut app, "polish", true);
    app.visit(Method::Post, "/languages", &json!({}));
    all_done(&mut app)?;
    assert_eq!(text(&mut app), alone);
    Ok(())
}

#[test]
fn only_what_a_person_has_themselves_is_read_again() -> acloud::Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("fax.pdf", FAX)])?;
    turn(&mut app, "french", true);
    let other = app.stand_ins().add_folder(None, "Other");
    app.sign_in("2", "Ada");
    give(&mut app, "2", &other);
    assert_eq!(shelf(&mut app, "")["outdated"], json!(null));
    app.visit(Method::Post, "/languages", &json!({}));
    app.sign_in("1", "Rosa");
    assert_eq!(shelf(&mut app, "")["outdated"]["count"], 1);
    Ok(())
}
