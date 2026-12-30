use std::time::Duration;

use acloud::Timestamp;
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
    assert_eq!(see(&mut app, near)["total"], 2);
    app.run_job("look_for_shut", "")?;
    work(&mut app)?;
    assert_eq!(see(&mut app, near)["total"], 1);
    Ok(())
}

fn kept(app: &mut TestApp) -> acloud::Result<Vec<i64>> {
    ["photo", "source", "kept", "face", "someone"]
        .iter()
        .map(|table| {
            let sql = match *table {
                "photo" => r#"SELECT count(*) FROM "photo""#,
                "source" => r#"SELECT count(*) FROM "source""#,
                "kept" => r#"SELECT count(*) FROM "kept""#,
                "face" => r#"SELECT count(*) FROM "face""#,
                _ => r#"SELECT count(*) FROM "someone""#,
            };
            let count = app.run(|| statement(sql).one::<(i64,)>())?;
            Ok(count.unwrap_or_default().0)
        })
        .collect()
}

fn marked(app: &mut TestApp) -> acloud::Result<(String, i64, i64)> {
    let folder = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&folder), "beach.jpg", BEACH);
    pick(app, &folder)?;
    let beach = id_of(&see(app, "/"), "beach.jpg");
    act(app, "/favourite", &json!({ "ids": [beach], "on": true }));
    act(app, "/albums", &json!({ "name": "Summer", "ids": [beach] }));
    act(app, "/people/on", &json!({}));
    let who = crate::people::seen(app, "1", "Ada", &[beach], 1);
    let looked = r#"INSERT INTO "looked" ("photo", "version", "tries", "due")
        SELECT "id", "version", 1, NULL FROM "photo""#;
    app.run(|| statement(looked).execute())?;
    Ok((folder, beach, who))
}

#[test]
fn a_folder_closed_for_a_while_comes_back_with_all_its_marks() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, _, who) = marked(&mut app)?;
    let person = format!("/people/{who}");

    app.stand_ins().take_back_file("1", &folder);
    assert_eq!(see(&mut app, "/duplicates")["waiting"], 0);
    app.deliver_file_events()?;
    app.run_job("look_for_shut", "")?;
    app.run_job("look_after", "")?;
    work(&mut app)?;
    for address in ["/", "/favourites", "/people", "/albums/1"] {
        assert!(!said(&mut app, address).contains("beach.jpg"), "{address}");
    }
    assert_eq!(opened(&mut app, &person), Answer::NotFound);

    app.stand_ins().give_file("1", &folder, false);
    app.run_job("look_for_shut", "")?;
    work(&mut app)?;
    for address in ["/", "/favourites", "/albums/1", &person] {
        assert_eq!(names(&see(&mut app, address)), ["beach.jpg"], "{address}");
    }
    assert_eq!(kept(&mut app)?, [1; 5]);
    Ok(())
}

#[test]
fn what_is_gone_for_thirty_days_is_deleted_with_its_faces() -> acloud::Result<()> {
    let mut app = started()?;
    let other = app.stand_ins().add_folder(None, "Other");
    pick(&mut app, &other)?;
    let (folder, ..) = marked(&mut app)?;
    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;
    work(&mut app)?;

    for (days, left) in [(29, 1), (31, 0)] {
        days_ago(&mut app, days)?;
        app.run_job("look_after", "")?;
        let kept = kept(&mut app)?;
        assert_eq!(kept, [left, left + 1, left, left, left], "{days} days");
    }
    Ok(())
}

#[test]
fn a_picture_closed_before_it_is_looked_at_waits_and_is_looked_at_later() -> acloud::Result<()> {
    let mut app = started()?;
    let folder = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&folder), "beach.jpg", BEACH);
    pick(&mut app, &folder)?;
    act(&mut app, "/people/on", &json!({}));
    app.stand_ins().take_back_file("1", &folder);
    assert_eq!(see(&mut app, "/people")["waiting"], 0);
    work(&mut app)?;
    let gone = r#"SELECT count(*) FROM "photo" WHERE "gone" IS NOT NULL"#;
    assert_eq!(app.run(|| statement(gone).one::<(i64,)>())?, Some((1,)));

    app.stand_ins().give_file("1", &folder, false);
    app.run_job("look_for_shut", "")?;
    work(&mut app)?;
    let looked = r#"SELECT count(*) FROM "looked" WHERE "due" IS NULL"#;
    assert_eq!(app.run(|| statement(looked).one::<(i64,)>())?, Some((1,)));
    Ok(())
}

#[test]
fn a_picture_put_into_the_trash_leaves_at_once_and_keeps_its_marks() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = trip(&mut app)?;
    let marked = json!({ "ids": [trip.beach_id], "on": true });
    act(&mut app, "/favourite", &marked);
    let check = format!("/photos/{}/check", trip.beach_id);
    act(&mut app, &check, &json!({}));
    assert_eq!(see(&mut app, "/")["total"], 2);

    app.sign_in("2", "Ben");
    act(&mut app, &check, &json!({}));
    app.sign_in("1", "Ada");
    assert_eq!(see(&mut app, "/")["total"], 2);

    app.stand_ins().remove_file(&trip.beach);
    act(&mut app, &check, &json!({}));
    let gone = r#"SELECT count(*) FROM "photo" WHERE "gone" IS NOT NULL AND "favourite""#;
    assert_eq!(app.run(|| statement(gone).one::<(i64,)>())?, Some((1,)));
    assert_eq!(names(&see(&mut app, "/")), ["plain.png"]);
    Ok(())
}

#[test]
fn a_picture_taken_out_of_the_trash_again_is_back_at_the_next_look() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = marked(&mut app)?;
    let check = format!("/photos/{beach}/check");
    app.stand_ins().take_back_file("1", &folder);
    act(&mut app, &check, &json!({}));
    assert_eq!(names(&see(&mut app, "/favourites")), Vec::<String>::new());

    app.stand_ins().give_file("1", &folder, false);
    act(&mut app, &check, &json!({}));
    assert_eq!(names(&see(&mut app, "/favourites")), ["beach.jpg"]);
    Ok(())
}

fn days_ago(app: &mut TestApp, days: u64) -> acloud::Result<()> {
    for since in [
        r#"UPDATE "photo" SET "gone" = $1 WHERE "gone" IS NOT NULL"#,
        r#"UPDATE "source" SET "gone" = $1 WHERE "gone" IS NOT NULL"#,
    ] {
        let day = Duration::from_secs(days * 24 * 60 * 60);
        app.run(|| statement(since).bind(Timestamp::now().minus(day)).execute())?;
    }
    Ok(())
}

#[test]
fn the_days_count_for_who_is_here_and_lost_the_only_folder() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, ..) = marked(&mut app)?;
    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;
    work(&mut app)?;
    for (days, left) in [(29, 1), (31, 0)] {
        days_ago(&mut app, days)?;
        app.run_job("look_after", "")?;
        assert_eq!(kept(&mut app)?, [left; 5], "{days} days");
    }
    Ok(())
}

#[test]
fn the_days_do_not_count_while_an_account_is_switched_off() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, _, who) = marked(&mut app)?;
    app.stand_ins().send_away("1");
    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;
    work(&mut app)?;
    days_ago(&mut app, 90)?;
    app.run_job("look_after", "")?;
    assert_eq!(kept(&mut app)?, [1; 5]);

    app.stand_ins().give_file("1", &folder, false);
    app.run_job("look_after", "")?;
    work(&mut app)?;
    let person = format!("/people/{who}");
    assert_eq!(names(&see(&mut app, &person)), ["beach.jpg"]);
    Ok(())
}
