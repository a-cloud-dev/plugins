use acloud::db::statement;
use acloud::http::Method;
use acloud::prelude::Json;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;
use acloud::{Result, Timestamp};

use super::world::{
    LETTER, MIXED, all_done, folder_with, give, names, props, settle, shelf, started,
};

pub fn count(app: &mut TestApp, text: &'static str) -> Result<i64> {
    let found = app.run(|| statement(text).one::<(i64,)>())?;
    Ok(found.map_or(0, |(count,)| count))
}

fn put(app: &mut TestApp, path: &str, ids: &[&Value], more: (&str, Value)) -> Value {
    let mut input = json!({ "ids": ids });
    input[more.0] = more.1;
    if path == "/tags" {
        input["on"] = json!(true);
    }
    props(app.visit(Method::Post, path, &input))
}

fn noted(app: &mut TestApp, content: &[u8]) -> Result<(String, String)> {
    let folder = folder_with(app, &[("power.pdf", content)])?;
    let row = shelf(app, "")["rows"][0].clone();
    put(app, "/tags", &[&row["id"]], ("tag", json!("Home")));
    put(
        app,
        "/fields",
        &[&row["id"]],
        ("fields", json!({ "sender": "Stadtwerk" })),
    );
    all_done(app)?;
    Ok((folder, row["file"].as_str().unwrap_or_default().to_owned()))
}

fn has_notes(shelf: &Value) -> bool {
    let row = &shelf["rows"][0];
    row["tags"].as_array().map(Vec::len) == Some(1) && !row["sender"].is_null()
}

fn many(app: &mut TestApp) -> Result<()> {
    app.run(|| {
        statement(
            r#"INSERT INTO "source" ("person", "folder", "name", "run", "is_open", "due", "walked",
                                     "since")
               VALUES ('1', 'far', 'Far', 1, false, $1, $1, $1)"#,
        )
        .bind(Timestamp::from_unix_seconds(33_000_000_000))
        .execute()?;
        statement(
            r#"INSERT INTO "place" ("source", "person", "folder", "name", "run", "listed", "mixed",
                                    "checked", "others")
               SELECT "id", '1', 'far', 'Far', 1, 1, false, "due", 0 FROM "source"
               WHERE "folder" = 'far'"#,
        )
        .execute()?;
        for part in 0..20_i64 {
            statement(
                r#"INSERT INTO "paper" ("file", "version", "name", "folded", "size", "changed",
                                        "state", "turn", "due", "tries", "pages", "told", "wordless")
                   SELECT concat('far-', $2, '-', e.at), '1', 'far.pdf', 'far.pdf', 1, $1, 'done', 0,
                          $1, 0, 1, 99, false
                   FROM jsonb_array_elements($3) WITH ORDINALITY AS e(one, at)"#,
            )
            .bind(Timestamp::now())
            .bind(part)
            .bind(Json(vec![0; 1_000]))
            .execute()?;
        }
        statement(
            r#"INSERT INTO "document" ("person", "paper", "place", "run", "added", "is_stale",
                                       "settled")
               SELECT '1', w."id", p."id", 1, $1, false, '' FROM "paper" w
               JOIN "place" p ON p."folder" = 'far' WHERE w."name" = 'far.pdf'"#,
        )
        .bind(Timestamp::now())
        .execute()
    })?;
    Ok(())
}

#[test]
fn at_the_limit_known_documents_stay_and_the_page_says_so() -> Result<()> {
    let mut app = started()?;
    let (folder, _) = noted(&mut app, LETTER)?;
    let before = shelf(&mut app, "?words=20815");
    many(&mut app)?;

    app.stand_ins().add_file(Some(&folder), "late.pdf", LETTER);
    app.deliver_file_events()?;
    app.run(|| {
        statement(r#"UPDATE "source" SET "due" = $1 WHERE "folder" <> 'far'"#)
            .bind(Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    app.news_were_missed()?;
    let after = shelf(&mut app, "?words=20815");

    assert_eq!(names(&after), ["power.pdf"]);
    assert!(has_notes(&after));
    assert_eq!(before["full"], json!(false));
    assert_eq!(after["full"], json!(true));
    Ok(())
}

#[test]
fn a_right_that_comes_back_brings_every_note_back() -> Result<()> {
    let mut app = started()?;
    let (folder, _) = noted(&mut app, LETTER)?;

    app.stand_ins().set_owner(&folder, "9");
    let closed = shelf(&mut app, "");
    app.stand_ins().set_owner(&folder, "1");
    let again = shelf(&mut app, "");

    assert_eq!(names(&closed), Vec::<String>::new());
    assert_eq!(closed["folders"], json!([]));
    assert_eq!(names(&again), ["power.pdf"]);
    assert!(has_notes(&again));
    Ok(())
}

#[test]
fn a_folder_taken_out_makes_no_other_folder_a_shared_one() -> Result<()> {
    let mut app = started()?;
    for number in 0..12 {
        let folder = app.stand_ins().add_folder(None, &format!("Own {number}"));
        app.stand_ins().add_file(Some(&folder), "a.pdf", LETTER);
        give(&mut app, "1", &folder);
    }
    app.sign_in("2", "Ada");
    let mut given = Vec::new();
    for name in ["Hers", "Left"] {
        let folder = app.stand_ins().add_folder(None, name);
        app.stand_ins().set_owner(&folder, "2");
        give(&mut app, "2", &folder);
        given.push(folder);
    }
    let only_given = app.stand_ins().add_folder(None, "Never taken in");
    app.stand_ins().set_owner(&only_given, "2");
    app.stand_ins().give_file("2", &only_given, false);
    app.run_workers()?;
    let folders = shelf(&mut app, "")["folders"].clone();
    let mut left = folders.as_array().into_iter().flatten();
    let left = left.rfind(|folder| folder["name"] == "Left");
    let path = format!(
        "/folders/{}",
        left.map_or(json!(0), |left| left["source"].clone())
    );
    app.visit(Method::Delete, &path, &json!({}));
    settle(&mut app)?;
    let of_two = shelf(&mut app, "");
    let mixed = count(
        &mut app,
        r#"SELECT count(*) FROM "place" p JOIN "source" s ON s."id" = p."source"
           WHERE p."mixed" AND s."name" NOT IN ('Left', 'Never taken in')"#,
    )?;
    app.sign_in("1", "Bea");
    let of_one = shelf(&mut app, "");

    assert_eq!(mixed, 0);
    assert_eq!(of_one["total"], 12);
    assert_eq!(of_two["folders"].as_array().map(Vec::len), Some(1));
    give(&mut app, "2", &given[1]);
    app.sign_in("2", "Ada");
    app.visit(Method::Post, "/folders", &json!({ "folder": given[1] }));
    settle(&mut app)?;
    assert_eq!(
        shelf(&mut app, "")["folders"].as_array().map(Vec::len),
        Some(2)
    );
    Ok(())
}

#[test]
fn a_page_asks_for_the_right_and_leaves_the_listing_to_the_worker() -> Result<()> {
    let mut app = started()?;
    let folder = folder_with(&mut app, &[("first.pdf", LETTER)])?;
    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), false);
    app.sign_in("2", "Ada");
    give(&mut app, "2", &folder);
    settle(&mut app)?;
    settle(&mut app)?;
    app.stand_ins().add_file(Some(&folder), "second.pdf", MIXED);
    app.run(|| {
        statement(r#"UPDATE "place" SET "checked" = $1"#)
            .bind(Timestamp::from_unix_seconds(0))
            .execute()?;
        statement(r#"UPDATE "source" SET "name" = "name""#).execute()
    })?;
    let at_once = shelf(&mut app, "");
    settle(&mut app)?;
    let later = shelf(&mut app, "");

    assert_eq!(names(&at_once), ["first.pdf"]);
    assert_eq!(later["total"], 2);
    Ok(())
}

#[test]
fn a_document_that_was_given_up_is_read_again() -> Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("power.pdf", LETTER)])?;
    let row = shelf(&mut app, "")["rows"][0].clone();
    app.run(|| {
        statement(r#"DELETE FROM "sheet""#).execute()?;
        statement(r#"UPDATE "paper" SET "state" = 'failed', "reason" = 'stopped', "pages" = 0"#)
            .execute()
    })?;

    app.sign_in("2", "Ada");
    app.visit(Method::Post, "/again", &json!({ "ids": [row["id"]] }));
    app.sign_in("1", "Bea");
    let still = shelf(&mut app, "");
    app.visit(Method::Post, "/again", &json!({ "ids": [row["id"]] }));
    all_done(&mut app)?;
    let after = shelf(&mut app, "?words=20815");

    assert_eq!(still["rows"][0]["reason"], "stopped");
    assert_eq!(names(&after), ["power.pdf"]);
    assert_eq!(after["rows"][0]["reason"], json!(null));
    Ok(())
}

#[test]
fn several_documents_are_never_cleared_and_a_change_to_them_is_undone() -> Result<()> {
    let mut app = started()?;
    folder_with(&mut app, &[("a.pdf", LETTER), ("b.pdf", MIXED)])?;
    let rows = shelf(&mut app, "?order=name")["rows"].clone();
    let ids = [&rows[0]["id"], &rows[1]["id"]];
    put(
        &mut app,
        "/fields",
        &ids[..1],
        ("fields", json!({ "sender": "Stadtwerk", "number": "7" })),
    );
    put(&mut app, "/tags", &ids[..1], ("tag", json!("Home")));
    all_done(&mut app)?;
    let before = shelf(&mut app, "?order=name")["rows"].clone();

    put(
        &mut app,
        "/fields",
        &ids,
        ("fields", json!({ "number": " " })),
    );
    let refused = shelf(&mut app, "?order=name")["rows"].clone();
    let sender = put(
        &mut app,
        "/fields",
        &ids,
        ("fields", json!({ "sender": "Hafen" })),
    );
    let changed = shelf(&mut app, "?order=name")["rows"].clone();
    app.sign_in("2", "Ada");
    app.visit(Method::Post, &format!("/undone/{sender}"), &json!({}));
    app.sign_in("1", "Bea");
    let not_by_another = shelf(&mut app, "?order=name")["rows"].clone();
    app.visit(Method::Post, &format!("/undone/{sender}"), &json!({}));
    let undone = shelf(&mut app, "?order=name")["rows"].clone();
    let tag = put(&mut app, "/tags", &ids, ("tag", json!("Home")));
    app.visit(Method::Post, &format!("/undone/{tag}"), &json!({}));
    all_done(&mut app)?;
    let untagged = shelf(&mut app, "?order=name")["rows"].clone();

    assert_eq!(refused[0]["about"]["number"], "7");
    assert_eq!(changed[0]["sender"], changed[1]["sender"]);
    assert_eq!(not_by_another[1]["sender"], changed[1]["sender"]);
    for at in 0..2 {
        assert_eq!(undone[at]["sender"], before[at]["sender"]);
        assert_eq!(
            undone[at]["about"]["checked"],
            before[at]["about"]["checked"]
        );
        assert_eq!(untagged[at]["tags"], before[at]["tags"]);
    }
    Ok(())
}

#[test]
fn a_file_back_from_the_bin_has_its_fields_and_no_word_stays_meanwhile() -> Result<()> {
    let mut app = started()?;
    let (folder, file) = noted(&mut app, LETTER)?;

    app.stand_ins().set_owner(&folder, "9");
    app.stand_ins().write_file(&file, LETTER);
    app.deliver_file_events()?;
    let away = shelf(&mut app, "");
    let words = count(&mut app, r#"SELECT count(*) FROM "sheet""#)?;
    let learnt = count(
        &mut app,
        r#"SELECT count(*) FROM "paper" WHERE "traits" IS NOT NULL OR "facts" IS NOT NULL"#,
    )?;
    app.stand_ins().set_owner(&folder, "1");
    settle(&mut app)?;
    let back = shelf(&mut app, "?words=20815");

    assert_eq!(away["state"]["all"], 0);
    assert_eq!((words, learnt), (0, 0));
    assert_eq!(names(&back), ["power.pdf"]);
    assert!(has_notes(&back));
    Ok(())
}

pub fn a_year_goes_by(app: &mut TestApp) -> Result<()> {
    app.run(|| {
        statement(r#"UPDATE "document" SET "lost" = $1 WHERE "lost" IS NOT NULL"#)
            .bind(Timestamp::now().minus(std::time::Duration::from_secs(366 * 24 * 3_600)))
            .execute()
    })?;
    app.run(|| {
        statement(r#"UPDATE "source" SET "due" = $1"#)
            .bind(Timestamp::from_unix_seconds(0))
            .execute()
    })?;
    settle(app)
}

pub const PAPERS: &str = r#"SELECT count(*) FROM "paper""#;

#[test]
fn a_folder_given_again_has_its_notes_and_they_go_after_a_year() -> Result<()> {
    let mut app = started()?;
    let (folder, _) = noted(&mut app, LETTER)?;
    folder_with(&mut app, &[])?;

    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;
    let words = count(&mut app, r#"SELECT count(*) FROM "sheet""#)?;
    give(&mut app, "1", &folder);
    settle(&mut app)?;
    let back = shelf(&mut app, "?words=20815");
    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;
    a_year_goes_by(&mut app)?;

    assert_eq!(words, 0);
    assert!(has_notes(&back));
    assert_eq!(count(&mut app, PAPERS)?, 0);
    Ok(())
}

#[test]
fn a_year_does_not_count_while_a_person_may_open_nothing_at_all() -> Result<()> {
    let mut app = started()?;
    let (folder, _) = noted(&mut app, LETTER)?;
    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;
    a_year_goes_by(&mut app)?;
    assert_eq!(count(&mut app, PAPERS)?, 1);
    assert_eq!(count(&mut app, r#"SELECT count(*) FROM "sheet""#)?, 0);

    give(&mut app, "1", &folder);
    settle(&mut app)?;
    let back = shelf(&mut app, "?words=20815");
    assert!(has_notes(&back));
    Ok(())
}

#[test]
fn a_closed_folder_is_looked_at_again_within_an_hour() -> Result<()> {
    let mut app = started()?;
    let (folder, _) = noted(&mut app, LETTER)?;
    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;
    settle(&mut app)?;
    let soon = app.run(|| {
        statement(r#"SELECT count(*) FROM "source" WHERE "due" < $1"#)
            .bind(Timestamp::now().plus(std::time::Duration::from_secs(3_660)))
            .one::<(i64,)>()
    })?;
    assert_eq!(soon, Some((1,)));
    Ok(())
}
