use acloud::blobs;
use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::{Answer, FileSource};
use acloud::serde_json::json;
use acloud::testing::TestApp;

use super::order::{post, row, three};
use super::world::{props, started};

fn asked(path: &str, ids: Option<&str>, has_files: bool) -> String {
    let wanted = "%7B%22words%22%3A%22hafenwerk%22%7D";
    let ids = match ids {
        Some(ids) if ids.starts_with('&') => ids.to_owned(),
        Some(ids) => format!("&ids={ids}"),
        None => String::new(),
    };
    format!("{path}?wanted={wanted}&files={has_files}{ids}")
}

fn made(app: &mut TestApp, ids: Option<&str>, has_files: bool) -> acloud::Result<Vec<u8>> {
    let answer = app.visit(Method::Get, &asked("/exports", ids, has_files), &json!({}));
    let Answer::Page(screen) = answer else {
        return Ok(Vec::new());
    };
    let file = screen.files.iter().find(|file| file.key == "export");
    match file.map(|file| &file.source) {
        Some(FileSource::Blob(id)) => app.run(|| blobs::get(id)?.bytes()),
        _ => Ok(Vec::new()),
    }
}

fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|one| one == part)
}

#[test]
fn what_was_found_goes_into_one_file_with_its_table() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    post(&mut app, "/notes", &json!({ "ids": [id], "text": "=1+1" }));
    post(
        &mut app,
        "/tags",
        &json!({ "ids": [id], "tag": "Auto", "on": true }),
    );
    let size = props(app.visit(Method::Get, &asked("/exports/size", None, true), &json!({})));
    assert_eq!((&size["count"], &size["fits"]), (&json!(2), &json!(true)));

    let table = String::from_utf8(made(&mut app, None, false)?).unwrap_or_default();
    let line = "a.pdf,Hafenwerk GmbH,Invoice,2025-08-18,1309.00,EUR,HW-2041,Auto,,,'=1+1,1,no";
    assert!(table.contains(line), "{table}");
    assert_eq!(table.lines().count(), 3);
    assert!(!table.contains("c.pdf"));

    let pack = made(&mut app, None, true)?;
    for part in [
        "a.pdf",
        "b.pdf",
        "Documents.csv",
        line,
        "Reparatur der Bremsen",
    ] {
        assert!(holds(&pack, part.as_bytes()), "{part}");
    }
    let one = String::from_utf8(made(&mut app, Some(&id.to_string()), false)?).unwrap_or_default();
    assert_eq!(one.lines().count(), 2);
    Ok(())
}

#[test]
fn nothing_closed_taken_out_or_of_others_gets_in() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    post(&mut app, "/away", &json!({ "ids": [id], "on": true }));
    let table = String::from_utf8(made(&mut app, None, false)?).unwrap_or_default();
    assert!(
        table.contains("b.pdf") && !table.contains("a.pdf"),
        "{table}"
    );

    app.sign_in("2", "Ada");
    assert!(made(&mut app, Some(&id.to_string()), true)?.is_empty());
    app.sign_in("1", "Bea");
    app.stand_ins().take_back_file("1", &folder);
    let size = props(app.visit(Method::Get, &asked("/exports/size", None, true), &json!({})));
    assert_eq!((&size["count"], &size["fits"]), (&json!(0), &json!(false)));
    assert!(made(&mut app, None, true)?.is_empty());
    Ok(())
}

#[test]
fn a_made_file_is_let_go_after_an_hour() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    assert!(!made(&mut app, None, false)?.is_empty());
    let count = |app: &mut TestApp| {
        app.run(|| statement(r#"SELECT count(*) FROM "bundle""#).one::<(i64,)>())
    };
    super::world::settle(&mut app)?;
    assert_eq!(count(&mut app)?, Some((1,)));
    app.run(|| {
        statement(r#"UPDATE "bundle" SET "made" = $1"#)
            .bind(acloud::Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    super::world::settle(&mut app)?;
    assert_eq!(count(&mut app)?, Some((0,)));
    Ok(())
}

fn part(app: &mut TestApp, ids: &str) -> Option<i64> {
    let wanted = json!({ "wanted": "{\"words\":\"\"}", "files": true, "ids": ids });
    props(post(app, "/exports/parts", &wanted)).as_i64()
}

fn joined(app: &mut TestApp, parts: &str) -> acloud::Result<Vec<u8>> {
    made(app, Some(&format!("&parts={parts}")), true)
}

#[test]
fn more_files_than_go_at_once_are_gathered_in_parts() -> acloud::Result<()> {
    let mut app = started()?;
    let names: Vec<String> = (0..65).map(|at| format!("{at:02}.pdf")).collect();
    let bills: Vec<Vec<u8>> = (0..65)
        .map(|at| super::order::bill("Hafenwerk GmbH", &format!("HW-{at}"), "18.03.2025", "1,00"))
        .collect();
    let files: Vec<(&str, &[u8])> = names
        .iter()
        .map(|name| &**name)
        .zip(bills.iter().map(|one| &**one))
        .collect();
    super::world::folder_with(&mut app, &files)?;
    let size = props(app.visit(Method::Get, &asked("/exports/size", None, true), &json!({})));
    let parts = size["parts"].as_array().cloned().unwrap_or_default();
    assert_eq!(
        (parts.len(), &size["count"], &size["fits"]),
        (2, &json!(65), &json!(true))
    );
    assert!(made(&mut app, None, true)?.is_empty());

    let mut ids = Vec::new();
    for wanted in &parts {
        let wanted: Vec<String> = wanted
            .as_array()
            .into_iter()
            .flatten()
            .map(ToString::to_string)
            .collect();
        ids.extend(part(&mut app, &wanted.join(",")));
    }
    let list = ids
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    app.sign_in("2", "Ada");
    assert!(joined(&mut app, &list)?.is_empty());
    app.sign_in("1", "Bea");
    let gone = super::world::shelf(&mut app, "?words=datei:64")["rows"][0]["file"].clone();
    app.stand_ins()
        .remove_file(gone.as_str().unwrap_or_default());
    let pack = joined(&mut app, &list)?;
    for (name, bill) in names.iter().zip(&bills).take(64) {
        assert!(
            holds(&pack, name.as_bytes()) && holds(&pack, bill),
            "{name}"
        );
    }
    assert!(!holds(&pack, b"64.pdf") && !holds(&pack, &bills[64]));
    assert!(joined(&mut app, &list)?.is_empty());
    Ok(())
}
