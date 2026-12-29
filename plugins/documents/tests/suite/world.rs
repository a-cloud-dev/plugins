use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use documents as _;

pub const LETTER: &[u8] = include_bytes!("../sheets/letter.pdf");
pub const MIXED: &[u8] = include_bytes!("../sheets/mixed.pdf");
pub const FAX: &[u8] = include_bytes!("../sheets/fax.pdf");
pub const LOCKED: &[u8] = include_bytes!("../sheets/locked.pdf");
pub const EMPTY: &[u8] = include_bytes!("../sheets/empty.pdf");

pub fn started() -> acloud::Result<TestApp> {
    TestApp::start(env!("CARGO_MANIFEST_DIR"))
}

pub fn props(answer: Answer) -> Value {
    match answer {
        Answer::Page(screen) => from_str(&screen.props).unwrap_or_default(),
        Answer::Data(data) => from_str(&data).unwrap_or_default(),
        other => Value::String(format!("{other:?}")),
    }
}

pub fn shelf(app: &mut TestApp, query: &str) -> Value {
    props(app.visit(Method::Get, &format!("/{query}"), &json!({})))
}

pub fn names(shelf: &Value) -> Vec<String> {
    let rows = shelf["rows"].as_array().cloned().unwrap_or_default();
    let name = |row: &Value| row["name"].as_str().unwrap_or_default().to_owned();
    rows.iter().map(name).collect()
}

pub fn give(app: &mut TestApp, person: &str, folder: &str) {
    app.stand_ins().give_file(person, folder, false);
    app.visit(Method::Post, "/folders", &json!({ "folder": folder }));
}

pub fn folder_with(app: &mut TestApp, files: &[(&str, &[u8])]) -> acloud::Result<String> {
    let folder = app.stand_ins().add_folder(None, "Letters");
    for (name, content) in files {
        app.stand_ins().add_file(Some(&folder), name, content);
    }
    give(app, "1", &folder);
    app.run_workers()?;
    Ok(folder)
}

pub fn settle(app: &mut TestApp) -> acloud::Result<()> {
    app.deliver_file_events()?;
    app.run(|| {
        acloud::db::statement(r#"UPDATE "source" SET "due" = $1"#)
            .bind(acloud::Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    app.news_were_missed()
}
