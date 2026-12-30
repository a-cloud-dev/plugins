use acloud::db::statement;
use acloud::serde_json::json;
use acloud::sharing::Grantee;

use crate::kit::{
    BEACH, CLIP, LATE_EVENING, PLAIN, act, id_of, names, pick, pick_as, see, started, work,
};

#[test]
fn new_changed_and_deleted_files_follow() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let first = app.stand_ins().add_file(Some(&trip), "first.jpg", PLAIN);
    pick(&mut app, &trip)?;
    app.deliver_file_events()?;

    app.stand_ins().write_file(&first, BEACH);
    app.stand_ins().add_file(Some(&trip), "clip.mp4", CLIP);
    app.deliver_file_events()?;
    work(&mut app)?;
    let timeline = see(&mut app, "/");
    assert_eq!(names(&timeline), ["first.jpg", "clip.mp4"]);
    assert_eq!(timeline["cells"][0]["taken"], LATE_EVENING);

    app.stand_ins().remove_file(&first);
    app.deliver_file_events()?;
    assert_eq!(names(&see(&mut app, "/")), ["clip.mp4"]);
    Ok(())
}

#[test]
fn a_changed_picture_stays_a_favourite() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let first = app.stand_ins().add_file(Some(&trip), "first.png", PLAIN);
    pick(&mut app, &trip)?;
    let id = crate::kit::id_of(&see(&mut app, "/"), "first.png");
    let favourite = acloud::serde_json::json!({ "ids": [id], "on": true });
    crate::kit::act(&mut app, "/favourite", &favourite);

    app.stand_ins().write_file(&first, BEACH);
    app.deliver_file_events()?;
    work(&mut app)?;

    assert_eq!(names(&see(&mut app, "/favourites")), ["first.png"]);
    Ok(())
}

#[test]
fn a_new_file_is_read_at_once_and_not_after_a_pause() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    pick(&mut app, &trip)?;

    app.stand_ins().add_file(Some(&trip), "first.jpg", BEACH);
    app.deliver_file_events()?;
    app.run_workers()?;

    assert_eq!(see(&mut app, "/")["cells"][0]["taken"], LATE_EVENING);
    Ok(())
}

#[test]
fn a_folder_deleted_while_it_is_read_stops_nobody() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let lost = app.stand_ins().add_folder(Some(&trip), "Lost");
    pick(&mut app, &trip)?;
    app.stand_ins().remove_file(&lost);
    let waiting = r#"INSERT INTO "walk" ("source", "folder", "round", "due")
        SELECT "id", $1, "round", $2 FROM "source""#;
    app.run(|| {
        let now = acloud::Timestamp::now();
        statement(waiting).bind(lost.clone()).bind(now).execute()
    })?;

    let home = app.stand_ins().add_folder(None, "Home");
    app.stand_ins().add_file(Some(&home), "beach.jpg", BEACH);
    pick(&mut app, &home)?;
    assert_eq!(names(&see(&mut app, "/")), ["beach.jpg"]);
    let left = app.run(|| statement(r#"SELECT count(*) FROM "walk""#).one::<(i64,)>())?;
    assert_eq!(left, Some((0,)));
    Ok(())
}

#[test]
fn who_loses_a_shared_folder_learns_nothing_more_of_it() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    let ben = Grantee::User("2".to_owned());
    app.stand_ins().share_file(&trip, ben, false);
    pick(&mut app, &trip)?;
    pick_as(&mut app, ("2", "Ben"), &trip)?;
    act(&mut app, "/people/on", &json!({}));
    assert_eq!(names(&see(&mut app, "/")), ["beach.jpg"]);

    app.stand_ins().take_back_file("2", &trip);
    app.stand_ins().add_file(Some(&trip), "secret.jpg", BEACH);
    app.deliver_file_events()?;
    app.run_job("look_after", "")?;
    work(&mut app)?;
    let open = r#"SELECT count(*) FROM "photo" WHERE "person" = $1 AND "gone" IS NULL"#;
    let mut count = |person: &str| {
        let person = person.to_owned();
        app.run(|| statement(open).bind(person).one::<(i64,)>())
    };
    assert_eq!(count("2")?, Some((0,)));
    assert_eq!(count("1")?, Some((2,)));
    let secret = r#"SELECT count(*) FROM "photo" WHERE "person" = '2' AND "name" = 'secret.jpg'"#;
    assert_eq!(app.run(|| statement(secret).one::<(i64,)>())?, Some((0,)));
    Ok(())
}

#[test]
fn a_file_renamed_to_another_ending_and_back_keeps_its_marks() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let beach = app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    let id = id_of(&see(&mut app, "/"), "beach.jpg");
    act(&mut app, "/favourite", &json!({ "ids": [id], "on": true }));

    let text = app.stand_ins().add_file(Some(&trip), "beach.txt", BEACH);
    let now_is = |app: &mut acloud::testing::TestApp, file: &str| {
        let moved = r#"UPDATE "photo" SET "file" = $1"#;
        app.run(|| statement(moved).bind(file.to_owned()).execute())?;
        app.stand_ins().write_file(file, BEACH);
        app.deliver_file_events()
    };
    now_is(&mut app, &text)?;
    assert_eq!(see(&mut app, "/")["total"], 0);
    act(&mut app, &format!("/photos/{id}/check"), &json!({}));
    assert_eq!(see(&mut app, "/")["total"], 0);

    now_is(&mut app, &beach)?;
    work(&mut app)?;
    assert_eq!(names(&see(&mut app, "/favourites")), ["beach.jpg"]);
    Ok(())
}

#[test]
fn many_new_files_in_a_row_are_collected_for_a_minute() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    pick(&mut app, &trip)?;
    for name in ["a.jpg", "b.jpg", "c.jpg"] {
        app.stand_ins().add_file(Some(&trip), name, BEACH);
        app.deliver_file_events()?;
        app.run_workers()?;
    }
    let rounds = r#"SELECT "round" FROM "source""#;
    assert_eq!(app.run(|| statement(rounds).one::<(i64,)>())?, Some((2,)));
    assert_eq!(see(&mut app, "/")["total"], 1);

    work(&mut app)?;
    assert_eq!(see(&mut app, "/")["total"], 3);
    assert_eq!(app.run(|| statement(rounds).one::<(i64,)>())?, Some((3,)));
    Ok(())
}

#[test]
fn more_pictures_than_one_answer_holds_are_shown_without_the_deleted_one() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let beach = app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&trip), "plain.png", PLAIN);
    pick(&mut app, &trip)?;
    let twice = r#"INSERT INTO "photo" ("person", "file", "version", "name", "media_type", "size",
            "state", "tries", "due", "taken", "width", "height", "seconds", "camera", "lens",
            "exposure", "glance", "favourite", "archived", "title", "place", "place_de", "words",
            "single", "compared", "print", "sum")
        SELECT "person", "file" || $1, '1', 'far', 'image/jpeg', 9, 'read', 0, now(), 0, 9, 9, 0,
            '', '', '', '', false, false, '', '', '', '', false, true, '', '' FROM "photo""#;
    for round in 0..12 {
        let part = format!("-{round}");
        app.run(|| statement(twice).bind(part).execute())?;
    }
    app.stand_ins().remove_file(&beach);
    assert_eq!(names(&see(&mut app, "/")), ["plain.png"]);
    Ok(())
}

#[test]
fn a_picture_moved_out_of_the_folder_stays_hidden_after_its_details_were_opened()
-> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let before = app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    let id = id_of(&see(&mut app, "/"), "beach.jpg");
    let elsewhere = app.stand_ins().add_folder(None, "Elsewhere");
    app.stand_ins().give_file("1", &elsewhere, false);
    let moved = app
        .stand_ins()
        .add_file(Some(&elsewhere), "beach.jpg", BEACH);
    let to = r#"UPDATE "photo" SET "file" = $1"#;
    app.run(|| statement(to).bind(moved).execute())?;
    app.stand_ins().remove_file(&before);
    app.run(|| statement(r#"UPDATE "source" SET "again" = now()"#).execute())?;
    work(&mut app)?;
    assert_eq!(see(&mut app, "/")["total"], 0);

    app.run(|| statement(r#"UPDATE "photo" SET "gone" = now()"#).execute())?;
    act(&mut app, &format!("/photos/{id}/check"), &json!({}));
    work(&mut app)?;
    assert_eq!(see(&mut app, "/")["total"], 0);
    Ok(())
}
