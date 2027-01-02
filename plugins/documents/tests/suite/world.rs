use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use documents as _;

pub const LETTER: &[u8] = include_bytes!("../sheets/letter.pdf");
pub const MIXED: &[u8] = include_bytes!("../sheets/mixed.pdf");
pub const FAX: &[u8] = include_bytes!("../sheets/fax.pdf");
pub const KEPT: &[u8] = include_bytes!("../sheets/kept.pdf");
pub const LOCKED: &[u8] = include_bytes!("../sheets/locked.pdf");
pub const FRENCH: &[u8] = include_bytes!("../sheets/french.pdf");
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
    all_done(app)?;
    Ok(folder)
}

pub fn settle(app: &mut TestApp) -> acloud::Result<()> {
    app.deliver_file_events()?;
    app.run(|| {
        acloud::db::statement(r#"UPDATE "source" SET "due" = $1"#)
            .bind(acloud::Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    all_done(app)
}

pub fn all_done(app: &mut TestApp) -> acloud::Result<()> {
    for _ in ["walked", "read", "ordered"] {
        app.news_were_missed()?;
    }
    Ok(())
}

fn letter(one: char) -> String {
    let code = u32::from(one);
    match one {
        '(' | ')' | '\\' => format!("\\{one}"),
        _ if code < 128 => one.to_string(),
        _ => format!("\\{code:03o}"),
    }
}

pub fn written(lines: &[&str]) -> Vec<u8> {
    let mut text = String::from("BT /F 11 Tf 60 780 Td 16 TL\n");
    for line in lines {
        let line: String = line.chars().map(letter).collect();
        text.push_str(&format!("({line}) Tj T*\n"));
    }
    text.push_str("ET");
    let font = "<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>";
    let parts = [
        "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
        "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_owned(),
        format!(
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents 4 0 R/Resources<</Font<</F {font}>>>>>>"
        ),
        format!("<</Length {}>>stream\n{text}\nendstream", text.len()),
    ];
    let mut file = String::from("%PDF-1.4\n");
    let mut starts = String::new();
    for (at, part) in parts.iter().enumerate() {
        starts.push_str(&format!("{:010} 00000 n \n", file.len()));
        file.push_str(&format!("{} 0 obj{part}endobj\n", at + 1));
    }
    let end = file.len();
    file.push_str(&format!(
        "xref\n0 5\n0000000000 65535 f \n{starts}trailer<</Size 5/Root 1 0 R>>\nstartxref\n{end}\n%%EOF"
    ));
    file.into_bytes()
}
