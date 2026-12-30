use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::kit::{BEACH, PLAIN, act, id_of, names, opened, pick, see, started, work};

struct Trip {
    beach: String,
    beach_id: i64,
    plain: String,
}

fn trip(app: &mut TestApp) -> acloud::Result<Trip> {
    let trip = app.stand_ins().add_folder(None, "Trip");
    let beach = app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    let plain = app.stand_ins().add_file(Some(&trip), "plain.png", PLAIN);
    pick(app, &trip)?;
    Ok(Trip {
        beach_id: id_of(&see(app, "/"), "beach.jpg"),
        beach,
        plain,
    })
}

fn said(app: &mut TestApp, address: &str) -> String {
    see(app, address).to_string()
}

fn hints(app: &mut TestApp) -> String {
    let asked = json!({ "words": "canon", "german": true });
    match app.visit(Method::Post, "/hints", &asked) {
        Answer::Data(hints) => hints,
        other => panic!("no hints: {other:?}"),
    }
}

#[test]
fn a_file_closed_a_moment_ago_is_nowhere_to_be_seen() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    let who = crate::people::seen(&mut app, "1", "Ada", &[trip.beach_id], 1);
    let camera = r#"UPDATE "photo" SET "camera" = 'Canon EOS 5D' WHERE "id" = $1"#;
    app.run(|| statement(camera).bind(trip.beach_id).execute())?;
    let shown = see(&mut app, "/search?q=beach");
    assert_eq!(names(&shown), ["beach.jpg"]);

    let before = hints(&mut app);
    app.stand_ins().remove_file(&trip.beach);
    let shown = see(&mut app, "/");
    assert_eq!(names(&shown), ["plain.png"]);
    assert_eq!(shown["total"], 1);
    assert_eq!(shown["days"].as_array().map(Vec::len), Some(2));
    for address in ["/search?q=beach", "/map", "/people", "/duplicates"] {
        let said = said(&mut app, address);
        assert!(!said.contains("beach.jpg"), "{address}");
        assert!(!said.contains(&trip.beach), "{address}");
    }
    assert_eq!(see(&mut app, "/people")["people"], json!([]));
    let person = opened(&mut app, &format!("/people/{who}"));
    assert_eq!(person, Answer::NotFound);
    let asked = json!({ "ids": [trip.beach_id] });
    let Answer::Data(named) = app.visit(Method::Post, "/named", &asked) else {
        panic!("no names");
    };
    assert_eq!(named, "[]");
    assert_ne!(before, "[]");
    assert_eq!(hints(&mut app), "[]");
    Ok(())
}

#[test]
fn a_closed_file_out_of_sight_is_no_longer_counted_after_the_hourly_look() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = trip(&mut app)?;
    let first = see(&mut app, "/")["cells"][0]["file"].clone();
    let last = if first == json!(trip.beach) {
        &trip.plain
    } else {
        &trip.beach
    };
    let sight = json!({ "start": 0, "most": 1, "lens": "all", "whole": [], "w": "a1" });
    act(&mut app, "/sight", &sight);
    let near = "/?w=a1";
    let count = |shown: &Value| shown["cells"].as_array().map(Vec::len);
    assert_eq!(count(&see(&mut app, near)), Some(1));

    app.stand_ins().remove_file(last);
    app.run_job("look_for_shut", "")?;
    work(&mut app)?;
    assert_eq!(see(&mut app, near)["total"], 1);
    Ok(())
}
