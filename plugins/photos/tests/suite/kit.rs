use std::time::Duration;

use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use photos as _;

pub const BEACH: &[u8] = include_bytes!("../pictures/beach.jpg");
pub const PLAIN: &[u8] = include_bytes!("../pictures/plain.png");
pub const CLIP: &[u8] = include_bytes!("../pictures/clip.mp4");
pub const LATE_EVENING: i64 = 1_715_988_600;

pub fn started() -> acloud::Result<TestApp> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("1", "Ada");
    Ok(app)
}

pub fn props(answer: Answer) -> Value {
    match answer {
        Answer::Page(screen) => from_str(&screen.props).unwrap_or_default(),
        Answer::Data(sent) => from_str(&sent).unwrap_or_default(),
        other => panic!("not a page: {other:?}"),
    }
}

pub fn opened(app: &mut TestApp, address: &str) -> Answer {
    match app.visit(Method::Get, address, &json!({})) {
        Answer::Redirect(to) if to.contains("w=") => app.visit(Method::Get, &to, &json!({})),
        answer => answer,
    }
}

pub fn answered(app: &mut TestApp, method: Method, address: &str, input: &Value) -> Answer {
    match app.visit(method, address, input) {
        Answer::Redirect(to) if to.contains("w=") => app.visit(Method::Get, &to, &json!({})),
        answer => answer,
    }
}

pub fn see(app: &mut TestApp, address: &str) -> Value {
    let answer = opened(app, address);
    assert!(
        matches!(answer, Answer::Page(_) | Answer::Data(_)),
        "{address}: {answer:?} {:?}",
        app.log()
    );
    props(answer)
}

pub fn act(app: &mut TestApp, address: &str, input: &Value) {
    let answer = app.visit(Method::Post, address, input);
    assert!(
        matches!(answer, Answer::Done | Answer::Redirect(_)),
        "{address}: {answer:?}"
    );
}

fn a_minute_later(app: &mut TestApp) -> acloud::Result<()> {
    let earlier = r#"UPDATE "source" SET "begun" = "begun" - interval '1 minute',
        "again" = "again" - interval '1 minute'"#;
    app.run(|| acloud::db::statement(earlier).execute())
        .map(|_| ())
}

pub fn work(app: &mut TestApp) -> acloud::Result<()> {
    a_minute_later(app)?;
    app.run_workers()?;
    for _ in 0..3 {
        app.let_pass(Duration::from_secs(31))?;
    }
    a_minute_later(app)
}

pub fn pick(app: &mut TestApp, folder: &str) -> acloud::Result<()> {
    app.stand_ins().give_file("1", folder, false);
    act(app, "/folders", &json!({ "folder": folder }));
    work(app)
}

pub fn pick_as(app: &mut TestApp, person: (&str, &str), folder: &str) -> acloud::Result<()> {
    app.sign_in(person.0, person.1);
    app.stand_ins().give_file(person.0, folder, false);
    act(app, "/folders", &json!({ "folder": folder }));
    work(app)
}

pub fn names(timeline: &Value) -> Vec<String> {
    let cells = timeline["cells"].as_array().cloned().unwrap_or_default();
    cells
        .iter()
        .filter_map(|cell| cell["name"].as_str().map(str::to_owned))
        .collect()
}

pub fn id_of(timeline: &Value, name: &str) -> i64 {
    let cells = timeline["cells"].as_array().cloned().unwrap_or_default();
    let found = cells.iter().find(|cell| cell["name"] == name);
    found
        .and_then(|cell| cell["id"].as_i64())
        .unwrap_or_default()
}
