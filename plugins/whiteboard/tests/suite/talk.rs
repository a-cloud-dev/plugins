use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use crate::files::{opened, props, shown, started};

fn doc(inside: &Value) -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": inside }] })
}

fn said(text: &str) -> Value {
    doc(&json!([{ "type": "text", "text": text }]))
}

fn spot() -> Value {
    json!({ "x": 10.5, "y": -20.0, "thing": "note1", "across": 0.5, "down": 0.25 })
}

fn write(app: &mut TestApp, file: &str, body: &Value, parent: Option<i64>) -> Answer {
    let new = json!({ "body": body, "parent": parent, "spot": spot() });
    app.visit(Method::Post, &format!("/edit/{file}/remarks"), &new)
}

fn written(app: &mut TestApp, file: &str, text: &str, parent: Option<i64>) -> i64 {
    let made = props(write(app, file, &said(text), parent));
    made["id"].as_i64().unwrap_or_default()
}

fn remarks(app: &mut TestApp, file: &str) -> Vec<Value> {
    let page = props(shown(app, file));
    page["remarks"].as_array().cloned().unwrap_or_default()
}

fn is_hidden(answer: &Answer) -> bool {
    matches!(answer, Answer::NotFound | Answer::Denied)
}

fn board(app: &mut TestApp, reads: &str) -> String {
    let file = opened(app, "Fair.excalidraw");
    let person = Grantee::User(reads.to_owned());
    app.stand_ins().share_file(&file, person, false);
    app.stand_ins().give_file(reads, &file, false);
    file
}

fn change(app: &mut TestApp, id: i64, what: &str, input: &Value) -> Answer {
    app.visit(Method::Put, &format!("/remarks/{id}{what}"), input)
}

#[test]
fn who_may_only_look_talks_too_and_the_file_stays_as_it_is() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app, "2");
    let first = written(&mut app, &file, "Is this right?", None);
    app.sign_in("2", "Ben Example");

    written(&mut app, &file, "I think so", Some(first));
    change(
        &mut app,
        first,
        "/reaction",
        &json!({ "sign": "👍", "given": true }),
    );
    let found = remarks(&mut app, &file);

    assert_eq!(found.len(), 2);
    assert_eq!(found[0]["spot"], spot());
    assert_eq!(found[0]["mine"], false);
    assert_eq!(found[0]["reactions"][0]["count"], 1);
    assert_eq!(found[0]["reactions"][0]["mine"], true);
    assert_eq!(found[1]["parent"], first);
    assert_eq!(found[1]["author"], "Ben Example");
    assert_eq!(
        app.stand_ins().file_versions(&file),
        vec![b"first".to_vec()]
    );
    Ok(())
}

#[test]
fn who_cannot_open_the_board_reaches_no_comment() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Secret.excalidraw");
    let first = written(&mut app, &file, "Between us", None);
    app.sign_in("2", "Ben Example");

    let tried = [
        write(&mut app, &file, &said("hello"), None),
        write(&mut app, &file, &said("hello"), Some(first)),
        change(&mut app, first, "", &json!({ "body": said("mine") })),
        change(&mut app, first, "/done", &json!({ "done": true })),
        change(
            &mut app,
            first,
            "/reaction",
            &json!({ "sign": "👍", "given": true }),
        ),
        app.visit(Method::Delete, &format!("/remarks/{first}"), &json!({})),
        app.visit(Method::Post, &format!("/remarks/{first}/back"), &json!({})),
        app.visit(
            Method::Get,
            &format!("/edit/{file}/talk/{first}"),
            &json!({}),
        ),
    ];

    assert!(tried.iter().all(is_hidden), "{tried:?}");
    Ok(())
}

#[test]
fn everybody_changes_only_their_own_words() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app, "2");
    let first = written(&mut app, &file, "Mine", None);
    app.sign_in("2", "Ben Example");
    let other = written(&mut app, &file, "Bens", None);

    let changed = change(&mut app, first, "", &json!({ "body": said("Yours") }));
    let done = change(&mut app, first, "/done", &json!({ "done": true }));
    let gone = app.visit(Method::Delete, &format!("/remarks/{first}"), &json!({}));
    app.sign_in("1", "Ada Example");
    let by_writer = change(&mut app, other, "", &json!({ "body": said("Yours") }));
    change(&mut app, other, "/done", &json!({ "done": true }));

    let refused = [changed, done, gone, by_writer];
    assert!(refused.iter().all(is_hidden), "{refused:?}");
    let found = remarks(&mut app, &file);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0]["body"], said("Mine"));
    assert_eq!(found[1]["done"], true);
    Ok(())
}

#[test]
fn a_deleted_thread_comes_back_whole_for_who_deleted_it() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app, "2");
    let first = written(&mut app, &file, "One", None);
    written(&mut app, &file, "Two", Some(first));
    app.visit(Method::Delete, &format!("/remarks/{first}"), &json!({}));
    let without = remarks(&mut app, &file).len();
    let late = write(&mut app, &file, &said("Three"), Some(first));

    app.sign_in("2", "Ben Example");
    let by_other = app.visit(Method::Post, &format!("/remarks/{first}/back"), &json!({}));
    app.sign_in("1", "Ada Example");
    app.visit(Method::Post, &format!("/remarks/{first}/back"), &json!({}));

    assert_eq!(without, 0);
    assert!(is_hidden(&late) && is_hidden(&by_other));
    assert_eq!(remarks(&mut app, &file).len(), 2);
    Ok(())
}

#[test]
fn an_answer_belongs_to_the_first_words_of_the_same_board() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "One.excalidraw");
    let other = opened(&mut app, "Two.excalidraw");
    let first = written(&mut app, &file, "One", None);
    let answer = written(&mut app, &file, "Two", Some(first));

    assert!(is_hidden(&write(&mut app, &other, &said("x"), Some(first))));
    assert!(is_hidden(&write(&mut app, &file, &said("x"), Some(answer))));
    Ok(())
}

#[test]
fn strange_words_places_and_signs_are_refused() -> acloud::Result<()> {
    let mut app = started()?;
    let file = opened(&mut app, "Fair.excalidraw");
    let first = written(&mut app, &file, "One", None);
    let path = format!("/edit/{file}/remarks");
    let far = json!({ "x": 1e300, "y": 0, "thing": null, "across": 0, "down": 0 });

    let empty = write(&mut app, &file, &said(" "), None);
    let placed = json!({ "body": said("x"), "parent": null, "spot": far });
    let placed = app.visit(Method::Post, &path, &placed);
    let word = change(
        &mut app,
        first,
        "/reaction",
        &json!({ "sign": "no", "given": true }),
    );

    for answer in [empty, placed, word] {
        assert!(matches!(answer, Answer::Invalid(_)), "{answer:?}");
    }
    Ok(())
}

#[test]
fn who_is_mentioned_and_who_took_part_hears_of_it() -> acloud::Result<()> {
    let mut app = started()?;
    let file = board(&mut app, "2");
    let mention = |id: i64| json!({ "type": "mention", "attrs": { "userId": id, "label": "x" } });

    let both = doc(&json!([mention(2), mention(3)]));
    let made = props(write(&mut app, &file, &both, None));
    let first = made["id"].as_i64().unwrap_or_default();
    app.sign_in("2", "Ben Example");
    written(&mut app, &file, "Here", Some(first));
    let sent = app.stand_ins().notifications.clone();
    let told: Vec<_> = sent
        .iter()
        .map(|one| (one.1.kind.as_str(), one.0.clone()))
        .collect();

    assert_eq!(made["missed"], true);
    assert_eq!(
        told,
        [
            ("mention", vec!["2".to_owned()]),
            ("answer", vec!["1".to_owned()])
        ]
    );
    let path = format!("/edit/{file}/talk/{first}");
    assert!(sent.iter().all(|one| one.1.path == path));
    Ok(())
}

#[test]
fn words_go_with_the_file_and_reactions_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    let gone = opened(&mut app, "Gone.excalidraw");
    let stays = opened(&mut app, "Stays.excalidraw");
    written(&mut app, &gone, "One", None);
    let kept = written(&mut app, &stays, "Two", None);
    change(
        &mut app,
        kept,
        "/reaction",
        &json!({ "sign": "👍", "given": true }),
    );

    app.stand_ins().remove_file(&gone);
    app.deliver_file_events()?;
    app.deliver(platform::PERSON_REMOVED, "1")?;

    let count: Option<(i64, i64)> = app.run(|| {
        acloud::db::statement(
            r#"SELECT (SELECT count(*) FROM "remark"), (SELECT count(*) FROM "reaction")"#,
        )
        .one()
    })?;
    assert_eq!(count, Some((1, 0)));
    Ok(())
}
