use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, from_str, json};
use acloud::testing::TestApp;
use office as _;

fn props(answer: Answer) -> Value {
    match answer {
        Answer::Page(screen) => from_str(&screen.props).unwrap_or_default(),
        Answer::Data(data) => from_str(&data).unwrap_or_default(),
        other => json!({ "not a page": format!("{other:?}") }),
    }
}

fn opened(app: &mut TestApp, name: &str) {
    let file = app.stand_ins().add_file(None, name, b"first");
    app.stand_ins().give_file("1", &file, true);
    app.visit(Method::Post, "/open", &json!({ "file": file }));
}

#[test]
fn every_file_ever_opened_is_found_by_the_words_of_its_name() -> acloud::Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    for number in 0..103 {
        opened(&mut app, &format!("Harbour plan {number}.docx"));
    }
    opened(&mut app, "Costs 100%.xlsx");

    let start = props(app.visit(Method::Get, "/", &json!({})));
    let mut found = |asked: &str| props(app.visit(Method::Get, asked, &json!({})));
    let names = |found: &Value| -> Vec<String> {
        let recent = found["recent"].as_array().into_iter().flatten();
        recent
            .map(|file| file["name"].as_str().unwrap_or_default().to_owned())
            .collect()
    };

    assert_eq!((names(&start).len(), &start["more"]), (100, &json!(true)));
    let oldest = found("/recent?limit=100&words=PLAN%20%20harbour%200");
    assert!(names(&oldest).contains(&"Harbour plan 0.docx".to_owned()));
    assert_eq!(
        names(&found("/recent?limit=100&words=0%25")),
        ["Costs 100%.xlsx"]
    );
    assert_eq!(
        names(&found("/recent?limit=100&kind=sheet&words=plan")).len(),
        0
    );
    let all = found("/recent?limit=200");
    assert_eq!((names(&all).len(), &all["more"]), (104, &json!(false)));
    Ok(())
}
