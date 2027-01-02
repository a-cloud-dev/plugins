use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use acloud::db::statement;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use super::kept::count;
use super::order::{bill, post, row};
use super::programs::read;
use super::world::{LETTER, MIXED, all_done, give, names, settle, shelf};

const LEFT: &str = include_str!("../sheets/left-by-0.1.0.sql");
const LAST_OF_THE_OLD: &str = "0008_kept_notes.sql";

fn old_then_new(name: &str) -> acloud::Result<TestApp> {
    let app = Path::new(env!("CARGO_MANIFEST_DIR"));
    let made = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if made.exists() {
        fs::remove_dir_all(&made)?;
    }
    fs::create_dir_all(made.join("migrations"))?;
    for part in ["Cargo.toml", "plugin.toml", "models"] {
        symlink(app.join(part), made.join(part))?;
    }
    for entry in fs::read_dir(app.join("migrations"))? {
        let entry = entry?;
        symlink(
            entry.path(),
            made.join("migrations").join(entry.file_name()),
        )?;
    }
    let between = format!("{LAST_OF_THE_OLD}.left.sql");
    fs::write(made.join("migrations").join(between), LEFT)?;
    TestApp::start(&made)
}

fn updated(name: &str) -> acloud::Result<TestApp> {
    let mut app = old_then_new(name)?;
    let bills = [
        bill(
            "Hafenwerk GmbH",
            "18.08.2025",
            "HW-2041",
            "Reparatur der Bremsen",
        ),
        bill(
            "Hafenwerk GmbH",
            "19.09.2025",
            "HW-2099",
            "neue Winterreifen bestellt",
        ),
        bill(
            "Tischlerei Öhlmann",
            "01.02.2024",
            "4711-08",
            "ein Schrank aus Eiche",
        ),
        bill(
            "Weberei Lindgren",
            "03.03.2024",
            "WL-5",
            "zwei Decken aus Wolle",
        ),
    ];
    let letters = app.stand_ins().add_folder(None, "Letters");
    for (name, content) in ["a.pdf", "b.pdf", "c.pdf", "d.pdf"].iter().zip(&bills) {
        app.stand_ins().add_file(Some(&letters), name, content);
    }
    for name in ["half.pdf", "scan.pdf"] {
        app.stand_ins().add_file(Some(&letters), name, MIXED);
    }
    let away = app.stand_ins().add_folder(None, "Away");
    app.stand_ins().add_file(Some(&away), "lost.pdf", LETTER);
    let desk = app.stand_ins().add_folder(None, "Post");
    app.stand_ins().give_file("1", &letters, false);
    app.stand_ins().give_file("1", &desk, true);
    app.run_workers()?;
    settle(&mut app)?;
    Ok(app)
}

fn named(shelf: &Value, group: &str, id: &Value) -> String {
    let all = shelf[group].as_array().cloned().unwrap_or_default();
    let found = all.into_iter().find(|one| one["id"] == *id);
    found.unwrap_or_default()["name"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn tags(app: &mut TestApp, name: &str) -> Vec<String> {
    let all = shelf(app, "");
    let ids = row(app, name)["tags"].clone();
    let ids = ids.as_array().into_iter().flatten();
    let mut tags: Vec<String> = ids.map(|id| named(&all, "tags", id)).collect();
    tags.sort();
    tags
}

#[test]
fn what_a_person_noted_in_the_first_version_is_there_after_the_update() -> acloud::Result<()> {
    let mut app = updated("noted")?;
    let all = shelf(&mut app, "");
    let (a, b, d) = (
        row(&mut app, "a.pdf"),
        row(&mut app, "b.pdf"),
        row(&mut app, "d.pdf"),
    );

    assert_eq!(all["state"]["all"], 6);
    assert_eq!(names(&shelf(&mut app, "?show=aside")), ["c.pdf"]);
    assert_eq!(tags(&mut app, "a.pdf"), ["Auto", "Garage", "Zuletzt"]);
    assert_eq!(tags(&mut app, "b.pdf"), ["Zuletzt"]);
    assert_eq!(named(&all, "senders", &a["sender"]), "Autohaus");
    assert_eq!(named(&all, "kinds", &a["kind"]), "Werkstatt");
    assert_eq!(a["date"], "2025-08-20");
    let about = |row: &Value| {
        ["amount", "currency", "number", "checked"].map(|name| row["about"][name].clone())
    };
    assert_eq!(
        about(&a),
        [json!(1_250), json!("CHF"), json!("N-7"), json!(false)]
    );
    assert_eq!(
        about(&b),
        [json!(130_900), json!("EUR"), json!("HW-2099"), json!(true)]
    );
    assert_eq!(named(&all, "senders", &d["sender"]), "Weberei Lindgren");
    Ok(())
}

#[test]
fn what_a_person_set_up_in_the_first_version_is_there_after_the_update() -> acloud::Result<()> {
    let mut app = updated("set-up")?;
    let all = shelf(&mut app, "");

    assert_eq!(all["views"][0]["name"], "Autos");
    assert_eq!(all["views"][0]["wanted"]["words"], "Bremsen");
    assert_eq!(all["desk"]["name"], "Post");
    assert_eq!(all["filing"]["name"], "Post");
    assert_eq!(read(&mut app, "documents/2/")["title"], "a");
    Ok(())
}

#[test]
fn what_was_away_during_the_update_comes_back_with_its_notes() -> acloud::Result<()> {
    let mut app = updated("away")?;
    give(&mut app, "1", "file-8");
    settle(&mut app)?;
    let all = shelf(&mut app, "");
    let lost = row(&mut app, "lost.pdf");

    assert_eq!(lost["id"], 1007);
    assert_eq!(tags(&mut app, "lost.pdf"), ["Haus"]);
    assert_eq!(named(&all, "senders", &lost["sender"]), "Stadtwerk");
    assert_eq!(names(&shelf(&mut app, "?words=20815")), ["lost.pdf"]);
    Ok(())
}

#[test]
fn the_last_change_of_the_first_version_can_still_be_undone() -> acloud::Result<()> {
    let mut app = updated("undone")?;
    post(&mut app, "/undone/1001", &json!({}));
    post(&mut app, "/reopened", &json!({ "ids": [1004] }));
    all_done(&mut app)?;

    assert_eq!(tags(&mut app, "a.pdf"), ["Auto", "Garage"]);
    assert_eq!(tags(&mut app, "b.pdf"), Vec::<String>::new());
    assert_eq!(row(&mut app, "a.pdf")["about"]["amount"], 1_250);
    assert_eq!(row(&mut app, "d.pdf")["about"]["checked"], false);
    Ok(())
}

#[test]
fn a_rule_of_the_first_version_goes_on_and_repeats_nothing() -> acloud::Result<()> {
    let mut app = updated("rule")?;
    app.run(|| statement(r#"UPDATE "document" SET "is_stale" = true"#).execute())?;
    let new = bill("Hafenwerk GmbH", "20.10.2025", "HW-3", "Bremsen und Licht");
    app.stand_ins().add_file(Some("file-1"), "new.pdf", &new);
    settle(&mut app)?;
    let confirmed = json!({ "ids": [row(&mut app, "new.pdf")["id"]] });
    post(&mut app, "/confirmed", &confirmed);
    all_done(&mut app)?;

    assert_eq!(tags(&mut app, "b.pdf"), ["Zuletzt"]);
    assert!(tags(&mut app, "new.pdf").contains(&"Garage".to_owned()));
    let rules = shelf(&mut app, "")["rules"].clone();
    assert_eq!(
        (&rules[0]["moment"], &rules[0]["words"]),
        (&json!("fits"), &json!("Bremsen"))
    );
    Ok(())
}

#[test]
fn notes_and_deadlines_can_be_added_to_old_documents_and_stay() -> acloud::Result<()> {
    let mut app = updated("added")?;
    let note = json!({ "ids": [1001], "text": "Werkstatt anrufen" });
    post(&mut app, "/notes", &note);
    let due = json!({ "ids": [1001], "day": "2099-01-31", "ahead": null, "done": false });
    post(&mut app, "/deadlines", &due);
    app.stand_ins().take_back_file("1", "file-1");
    settle(&mut app)?;
    assert!(names(&shelf(&mut app, "")).is_empty());
    give(&mut app, "1", "file-1");
    settle(&mut app)?;

    let a = row(&mut app, "a.pdf");
    assert_eq!((&a["id"], &a["notes"]), (&json!(1001), &json!(1)));
    assert_eq!(a["due"]["day"], "2099-01-31");
    assert_eq!(tags(&mut app, "a.pdf"), ["Auto", "Garage", "Zuletzt"]);
    Ok(())
}

#[test]
fn pages_the_first_version_was_reading_are_read_to_the_end() -> acloud::Result<()> {
    let mut app = updated("pages")?;
    let of_old = r#"SELECT count(*) FROM "sheet" WHERE "id" > 1000 AND "paper" IN (1005, 1006)"#;
    let open = r#"SELECT count(*) FROM "paper" WHERE "state" <> 'done' AND "state" <> 'gone'"#;
    let unread = r#"SELECT count(*) FROM "sheet" WHERE "state" IN ('scan', 'mark')"#;
    let pages = r#"SELECT count(*) FROM "sheet" WHERE "paper" IN (1005, 1006)"#;
    let pictures = r#"SELECT count(*) FROM "paper" WHERE "picture" IS NOT NULL"#;

    assert_eq!(count(&mut app, of_old)?, 3);
    assert_eq!(count(&mut app, pages)?, 4);
    assert_eq!((count(&mut app, open)?, count(&mut app, unread)?), (0, 0));
    assert_eq!(count(&mut app, pictures)?, 0);
    Ok(())
}
