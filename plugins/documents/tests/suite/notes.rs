use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use super::order::{confirm, post, row, three};
use super::programs::{read, send};
use super::world::{give, names, props, settle, shelf, started};

pub fn story(app: &mut TestApp, name: &str) -> Value {
    let path = format!("/documents/{}/story", row(app, name)["id"]);
    props(app.visit(Method::Get, &path, &json!({})))
}

fn steps(story: &Value) -> Vec<(String, String, Value, Value)> {
    let moments = story["moments"].as_array().cloned().unwrap_or_default();
    let all = moments.iter().flat_map(|moment| {
        let steps = moment["steps"].as_array().cloned().unwrap_or_default();
        steps.into_iter().map(|step| {
            let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
            let (was, now) = (step["was"].clone(), step["now"].clone());
            (text(&moment["by"]), text(&step["what"]), was, now)
        })
    });
    all.collect()
}

fn told(by: &str, what: &str, was: Value, now: Value) -> (String, String, Value, Value) {
    (by.to_owned(), what.to_owned(), was, now)
}

#[test]
fn a_note_is_kept_found_changed_and_taken_away() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    let note = json!({ "ids": [id], "text": "  Bei Käthe nachfragen  " });
    post(&mut app, "/notes", &note);
    let one = story(&mut app, "a.pdf")["notes"][0].clone();

    assert_eq!(one["text"], "Bei Käthe nachfragen");
    assert_eq!(row(&mut app, "a.pdf")["notes"], 1);
    for (words, found) in [
        ("nachfragen", vec!["a.pdf"]),
        ("notiz:kathe", vec!["a.pdf"]),
        ("note:bremsen", vec![]),
        ("note:empty", vec!["b.pdf", "c.pdf"]),
        ("-nachfragen", vec!["b.pdf", "c.pdf"]),
    ] {
        assert_eq!(
            names(&shelf(&mut app, &format!("?words={words}"))),
            found,
            "{words}"
        );
    }
    let path = format!("/notes/{}", one["id"]);
    app.visit(Method::Put, &path, &json!({ "text": "Erledigt" }));
    assert_eq!(story(&mut app, "a.pdf")["notes"][0]["text"], "Erledigt");
    app.visit(Method::Put, &path, &json!({ "text": "" }));
    assert_eq!(story(&mut app, "a.pdf")["notes"], json!([]));
    post(
        &mut app,
        "/notes",
        &json!({ "ids": [id], "text": "x".repeat(5_001) }),
    );
    post(&mut app, "/notes", &json!({ "ids": [id], "text": " " }));
    assert_eq!(row(&mut app, "a.pdf")["notes"], 0);
    Ok(())
}

#[test]
fn a_note_for_several_is_undone_without_touching_older_ones() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let [a, b] = ["a.pdf", "b.pdf"].map(|name| row(&mut app, name)["id"].clone());
    post(&mut app, "/notes", &json!({ "ids": [a], "text": "alt" }));
    let past = props(post(
        &mut app,
        "/notes",
        &json!({ "ids": [a, b], "text": "neu" }),
    ));
    assert_eq!(row(&mut app, "a.pdf")["notes"], 2);
    post(&mut app, &format!("/undone/{past}"), &json!({}));

    assert_eq!(story(&mut app, "a.pdf")["notes"][0]["text"], "alt");
    assert_eq!(row(&mut app, "b.pdf")["notes"], 0);
    Ok(())
}

#[test]
fn every_change_says_what_it_was_and_who_made_it() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    post(
        &mut app,
        "/fields",
        &json!({ "ids": [id], "fields": { "amount": "12,50" } }),
    );
    post(
        &mut app,
        "/fields",
        &json!({ "ids": [id], "fields": { "amount": "12,50" } }),
    );
    post(
        &mut app,
        "/tags",
        &json!({ "ids": [id], "tag": "Auto", "on": true }),
    );
    confirm(&mut app, "a.pdf");
    settle(&mut app)?;
    let mark = read(&mut app, "documents/?title__icontains=a")["results"][0]["id"].clone();
    let place = format!("documents/{mark}/");
    send(
        &mut app,
        ("PATCH", &place),
        &json!({ "created": "2025-08-19" }),
    );

    let found = steps(&story(&mut app, "a.pdf"));
    let wanted = [
        told(
            "program",
            "date",
            json!(["2025-08-18"]),
            json!(["2025-08-19"]),
        ),
        told("person", "sure", json!([]), json!(["yes"])),
        told("person", "tags", json!([]), json!(["Auto"])),
        told(
            "person",
            "amount",
            json!(["1309.00 EUR"]),
            json!(["12.50 EUR"]),
        ),
    ];
    assert_eq!(found, wanted);
    let history = read(&mut app, &format!("{place}history/"));
    assert_eq!(
        history[0]["changes"]["date"],
        json!(["2025-08-18", "2025-08-19"])
    );
    Ok(())
}

#[test]
fn what_a_rule_and_an_undo_did_is_told_as_theirs() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let rule = json!({ "words": "winterreifen", "tag": "Auto" });
    post(&mut app, "/rules", &rule);
    confirm(&mut app, "b.pdf");
    settle(&mut app)?;
    let [a, b] = ["a.pdf", "b.pdf"].map(|name| row(&mut app, name)["id"].clone());
    let fields = json!({ "ids": [a, b], "fields": { "number": "7" } });
    let past = props(post(&mut app, "/fields", &fields));
    post(&mut app, &format!("/undone/{past}"), &json!({}));

    let found = steps(&story(&mut app, "b.pdf"));
    assert_eq!(
        found[0],
        told("undo", "number", json!(["7"]), json!(["HW-2099"]))
    );
    assert!(
        found.contains(&told("rule", "tags", json!([]), json!(["Auto"]))),
        "{found:?}"
    );
    Ok(())
}

#[test]
fn notes_and_history_are_seen_by_their_person_only_and_only_with_the_file() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = three(&mut app)?;
    let id = row(&mut app, "a.pdf")["id"].clone();
    post(
        &mut app,
        "/notes",
        &json!({ "ids": [id], "text": "geheim" }),
    );
    let story = format!("/documents/{id}/story");
    let note = props(app.visit(Method::Get, &story, &json!({})))["notes"][0]["id"].clone();
    let change = format!("/notes/{note}");

    app.stand_ins().add_group("7", "Team", &["2"]);
    app.stand_ins()
        .share_file(&folder, Grantee::Group("7".to_owned()), false);
    app.sign_in("2", "Ada");
    give(&mut app, "2", &folder);
    app.run_workers()?;
    app.news_were_missed()?;
    assert_eq!(
        props(app.visit(Method::Get, &story, &json!({}))),
        json!("NotFound")
    );
    app.visit(Method::Put, &change, &json!({ "text": "fremd" }));
    post(&mut app, "/notes", &json!({ "ids": [id], "text": "fremd" }));
    assert!(names(&shelf(&mut app, "?words=geheim")).is_empty());
    assert_eq!(row(&mut app, "a.pdf")["notes"], 0);

    app.sign_in("1", "Bea");
    shelf(&mut app, "");
    let kept = props(app.visit(Method::Get, &story, &json!({})));
    assert_eq!(kept["notes"][0]["text"], "geheim");
    assert_eq!(kept["notes"].as_array().map(Vec::len), Some(1));
    app.stand_ins().take_back_file("1", &folder);
    assert_eq!(
        props(app.visit(Method::Get, &story, &json!({}))),
        json!("NotFound")
    );
    app.visit(Method::Put, &change, &json!({ "text": "blind" }));
    assert!(names(&shelf(&mut app, "?words=geheim")).is_empty());
    Ok(())
}

#[test]
fn programs_read_write_and_remove_notes() -> acloud::Result<()> {
    let mut app = started()?;
    three(&mut app)?;
    let mark = read(&mut app, "documents/?title__icontains=a")["results"][0]["id"].clone();
    let place = format!("documents/{mark}/notes/");
    let (status, all) = send(&mut app, ("POST", &place), &json!({ "note": "vom Handy" }));
    assert_eq!((status, &all[0]["note"]), (200, &json!("vom Handy")));
    let one = read(&mut app, &format!("documents/{mark}/"));
    assert_eq!(one["notes"][0]["note"], "vom Handy");
    assert_eq!(
        send(&mut app, ("POST", &place), &json!({ "note": "" })).0,
        400
    );

    let wrong = format!("{place}?id=999999");
    assert_ne!(send(&mut app, ("DELETE", &wrong), &json!({})).0, 200);
    let right = format!("{place}?id={}", all[0]["id"]);
    assert_eq!(
        send(&mut app, ("DELETE", &right), &json!({})),
        (200, json!([]))
    );
    Ok(())
}
