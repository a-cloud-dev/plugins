use acloud::http::Method;
use acloud::pages::{Answer, FileSource, Presentation};
use acloud::serde_json::json;

use crate::kit::{BEACH, CLIP, LATE_EVENING, PLAIN, act, id_of, names, pick, see, started};

const DAY: i64 = 86_400;

#[test]
fn a_picked_folder_becomes_a_timeline_by_the_day_a_picture_was_taken() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let inner = app.stand_ins().add_folder(Some(&trip), "Second week");
    let beach = app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&inner), "clip.MP4", CLIP);
    app.stand_ins()
        .add_file(Some(&trip), "notes.txt", b"no picture");
    pick(&mut app, &trip)?;

    let Answer::Page(screen) = app.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    let shown = screen
        .files
        .first()
        .map(|file| (&file.source, file.presentation));
    assert!(matches!(shown, Some((FileSource::File(id), Presentation::Thumbnail)) if *id == beach));
    let timeline = see(&mut app, "/");

    assert_eq!(names(&timeline), ["beach.jpg", "clip.MP4"]);
    assert_eq!(timeline["cells"][0]["taken"], LATE_EVENING);
    assert_eq!(timeline["cells"][1]["seconds"], 3);
    assert_eq!(
        timeline["days"],
        json!([LATE_EVENING / DAY, 1, 1_688_472_000 / DAY, 1])
    );
    assert_eq!(timeline["total"], 2);
    assert_eq!(
        timeline["work"],
        json!({ "waiting": 0, "odd": 0, "looking": false })
    );
    assert_eq!(timeline["sources"][0]["name"], "Trip");
    Ok(())
}

#[test]
fn one_picture_in_two_picked_folders_is_shown_once_and_stays_until_both_are_gone()
-> acloud::Result<()> {
    let mut app = started()?;
    let all = app.stand_ins().add_folder(None, "All");
    let trip = app.stand_ins().add_folder(Some(&all), "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &all)?;
    pick(&mut app, &trip)?;
    let timeline = see(&mut app, "/");
    assert_eq!(names(&timeline), ["beach.jpg"]);

    let sources = timeline["sources"].as_array().cloned().unwrap_or_default();
    let [first, second] = &sources[..] else {
        panic!("two folders");
    };
    app.visit(
        Method::Delete,
        &format!("/folders/{}", first["id"]),
        &json!({}),
    );
    assert_eq!(names(&see(&mut app, "/")), ["beach.jpg"]);
    app.visit(
        Method::Delete,
        &format!("/folders/{}", second["id"]),
        &json!({}),
    );
    assert_eq!(names(&see(&mut app, "/")), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_picture_that_cannot_be_read_is_shown_by_its_file_date_and_counted() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins()
        .add_file(Some(&trip), "broken.jpg", b"no picture");
    app.stand_ins().add_file(Some(&trip), "good.png", PLAIN);
    pick(&mut app, &trip)?;

    let timeline = see(&mut app, "/");

    assert_eq!(timeline["total"], 2);
    assert_eq!(
        timeline["work"],
        json!({ "waiting": 0, "odd": 1, "looking": false })
    );
    let broken = id_of(&timeline, "broken.jpg");
    assert_eq!(
        see(&mut app, &format!("/photos/{broken}"))["readable"],
        false
    );
    Ok(())
}

#[test]
fn favourites_and_the_archive_have_places_of_their_own() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&trip), "clip.mp4", CLIP);
    pick(&mut app, &trip)?;
    let timeline = see(&mut app, "/");
    let (beach, clip) = (id_of(&timeline, "beach.jpg"), id_of(&timeline, "clip.mp4"));

    act(
        &mut app,
        "/favourite",
        &json!({ "ids": [beach], "on": true }),
    );
    act(&mut app, "/hide", &json!({ "ids": [clip], "on": true }));

    assert_eq!(names(&see(&mut app, "/")), ["beach.jpg"]);
    assert_eq!(names(&see(&mut app, "/favourites")), ["beach.jpg"]);
    assert_eq!(names(&see(&mut app, "/archive")), ["clip.mp4"]);
    act(&mut app, "/hide", &json!({ "ids": [clip], "on": false }));
    assert_eq!(see(&mut app, "/")["total"], 2);
    Ok(())
}

#[test]
fn only_the_part_in_sight_is_sent() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    for number in 0..230 {
        let name = format!("{number:03}.png");
        app.stand_ins().add_file(Some(&trip), &name, PLAIN);
    }
    pick(&mut app, &trip)?;

    act(
        &mut app,
        "/sight",
        &json!({ "start": 200, "most": 50, "lens": "all", "whole": [] }),
    );
    let timeline = see(&mut app, "/");

    assert_eq!(timeline["total"], 230);
    assert_eq!(timeline["start"], 200);
    assert_eq!(names(&timeline).len(), 30);
    Ok(())
}

#[test]
fn a_photo_tells_its_details() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");

    let photo = see(&mut app, &format!("/photos/{beach}"));

    assert_eq!(photo["camera"], "Harbour H1");
    assert_eq!(
        (&photo["width"], &photo["height"]),
        (&json!(48), &json!(64))
    );
    assert_eq!(photo["latitude"].as_f64().map(f64::round), Some(48.0));
    Ok(())
}

#[test]
fn pictures_of_the_same_days_in_earlier_years_come_back() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&trip), "plain.png", PLAIN);
    pick(&mut app, &trip)?;
    let today = acloud::Timestamp::now().unix_seconds();
    let (year, days) = (31_556_952, |count: i64| count * DAY);
    for (name, taken) in [
        ("beach.jpg", today - 3 * year),
        ("plain.png", today - year / 2),
    ] {
        app.run(|| {
            acloud::db::statement(r#"UPDATE "photo" SET "taken" = $1 WHERE "name" = $2"#)
                .bind(taken)
                .bind(name.to_owned())
                .execute()
        })?;
    }

    let shown = see(&mut app, "/memories");
    assert_eq!(names(&shown), ["beach.jpg"]);
    assert!(
        (shown["cells"][0]["taken"].as_i64().unwrap_or_default() - today + 3 * year).abs()
            < days(1)
    );
    Ok(())
}

#[test]
fn today_is_the_day_where_the_person_lives() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    app.run(|| {
        acloud::db::statement(
            r#"UPDATE "photo" SET "taken" = floor(extract(epoch FROM
                   $1 AT TIME ZONE 'Pacific/Kiritimati' - interval '1 year' + interval '3 days'))::bigint"#,
        )
        .bind(acloud::Timestamp::now())
        .execute()
    })?;

    app.stand_ins().set_time_zone("1", "Pacific/Kiritimati");
    assert_eq!(names(&see(&mut app, "/memories")), ["beach.jpg"]);
    app.stand_ins().set_time_zone("1", "Etc/GMT+12");
    assert_eq!(see(&mut app, "/memories")["total"], 0);
    Ok(())
}
