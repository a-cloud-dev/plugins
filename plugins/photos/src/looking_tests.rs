use acloud::db::statement;
use acloud::host::SettingValue;
use acloud::prelude::*;
use acloud::testing::TestApp;
use sha2::{Digest, Sha256};

use crate::looking::{self, Seen, Task};
use crate::{consent, people};

fn started() -> acloud::Result<TestApp> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("1", "Ada");
    Ok(app)
}

fn photo(app: &mut TestApp, name: &'static str) -> acloud::Result<i64> {
    let folder = app.stand_ins().add_folder(None, name);
    let file = app.stand_ins().add_file(Some(&folder), name, b"");
    app.stand_ins().give_file("1", &folder, false);
    app.run(|| {
        let made: Option<(i64,)> = statement(
            r#"INSERT INTO "photo" ("person", "file", "version", "name", "media_type", "size",
                   "state", "tries", "due", "taken", "width", "height", "seconds", "camera",
                   "lens", "exposure", "glance", "favourite", "archived", "title", "place", "place_de", "words",
                           "single", "compared", "print", "sum")
               VALUES ('1', $1, '1', $2, 'image/jpeg', 9, 'read', 0, now(), 0, 9, 9, 0,
                   '', '', '', '', false, false, '', '', '', '', false, false, '', '') RETURNING "id""#,
        )
        .bind(file)
        .bind(name.to_owned())
        .one()?;
        Ok(made.unwrap_or_default().0)
    })
}

fn leaning(at: usize, to: usize, by: f32) -> Seen {
    let mut seen = face(at);
    seen.traits[at] = (1.0 - by * by).sqrt();
    seen.traits[to] = by;
    seen
}

fn someones(app: &mut TestApp) -> acloud::Result<Vec<(i64, i64)>> {
    app.run(|| statement(r#"SELECT "photo", "someone" FROM "face" ORDER BY "photo", "id""#).rows())
}

fn told(app: &mut TestApp, face: Seen) -> acloud::Result<i64> {
    let task = claimed(app)?;
    app.run(|| looking::keep(&task, vec![face]))?;
    Ok(task.photo)
}

fn hour_in(app: &mut TestApp, zone: &'static str) -> acloud::Result<i64> {
    let hour = app.run(|| {
        statement("SELECT cast(extract(hour FROM $1 AT TIME ZONE $2) AS bigint)")
            .bind(Timestamp::now())
            .bind(zone.to_owned())
            .one::<(i64,)>()
    })?;
    Ok(hour.unwrap_or_default().0)
}

fn only_between(app: &mut TestApp, from: i64, to: i64) {
    app.set_setting("first_look", SettingValue::Text("night".to_owned()));
    app.set_setting("night_from", SettingValue::Integer(from.rem_euclid(24)));
    app.set_setting("night_to", SettingValue::Integer(to.rem_euclid(24)));
}

fn face(at: usize) -> Seen {
    let mut traits = vec![0.0; 128];
    traits[at] = 1.0;
    Seen {
        left: 0.1,
        top: 0.1,
        width: 0.2,
        height: 0.2,
        traits,
    }
}

fn claimed(app: &mut TestApp) -> acloud::Result<Task> {
    app.run(|| looking::claim()?.ok_or_else(acloud::Error::not_found))
}

fn held(app: &mut TestApp) -> acloud::Result<(i64, i64)> {
    app.run(|| {
        let held: Option<(i64, i64)> =
            statement(r#"SELECT (SELECT count(*) FROM "face"), (SELECT count(*) FROM "someone")"#)
                .one()?;
        Ok(held.unwrap_or_default())
    })
}

#[test]
fn without_consent_no_picture_is_claimed() -> acloud::Result<()> {
    let mut app = started()?;
    photo(&mut app, "a.jpg")?;

    assert!(app.run(looking::claim)?.is_none());
    app.run(consent::give)?;
    assert!(app.run(looking::claim)?.is_some());
    Ok(())
}

#[test]
fn who_switches_off_while_a_picture_is_looked_at_keeps_nothing() -> acloud::Result<()> {
    let mut app = started()?;
    photo(&mut app, "a.jpg")?;
    app.run(consent::give)?;
    let task = claimed(&mut app)?;

    app.run(|| consent::take_back("1"))?;
    app.run(|| looking::keep(&task, vec![face(3)]))?;
    assert_eq!(held(&mut app)?, (0, 0));

    app.run(consent::give)?;
    app.run(|| looking::keep(&task, vec![face(3)]))?;
    assert_eq!(held(&mut app)?, (0, 0));
    Ok(())
}

#[test]
fn a_face_finds_its_person_but_two_faces_of_one_picture_stay_two() -> acloud::Result<()> {
    let mut app = started()?;
    photo(&mut app, "a.jpg")?;
    photo(&mut app, "b.jpg")?;
    app.run(consent::give)?;

    let first = claimed(&mut app)?;
    app.run(|| looking::keep(&first, vec![face(3), face(3)]))?;
    assert_eq!(held(&mut app)?, (2, 2));
    let second = claimed(&mut app)?;
    app.run(|| looking::keep(&second, vec![face(3)]))?;
    assert_eq!(held(&mut app)?, (3, 2));
    assert!(app.run(looking::claim)?.is_none());

    app.run(|| looking::keep(&second, vec![face(3)]))?;
    assert_eq!(held(&mut app)?, (3, 2));
    Ok(())
}

#[test]
fn the_weights_of_the_package_are_the_ones_we_made() -> acloud::Result<()> {
    let mut app = started()?;
    for line in include_str!("../models/models.sha256").lines() {
        let (sum, name) = line.split_once("  ").unwrap_or_default();
        let bytes = app.run(|| acloud::package::file(name)?.bytes())?;
        let found = Sha256::digest(&bytes);
        let found: String = found.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(found, sum, "{name}");
    }
    Ok(())
}

#[test]
fn a_correction_holds_for_the_pictures_that_come_later() -> acloud::Result<()> {
    let mut app = started()?;
    app.run(consent::give)?;
    let mut photos = Vec::new();
    for name in ["a.jpg", "b.jpg", "c.jpg"] {
        photo(&mut app, name)?;
        photos.push(told(&mut app, face(3))?);
    }
    photo(&mut app, "wrong.jpg")?;
    let wrong = told(&mut app, leaning(3, 4, 0.7))?;
    let before = someones(&mut app)?;
    let ada = before[0].1;
    assert!(before.iter().all(|(_, someone)| *someone == ada));

    app.run(|| people::without(ada, &[wrong]))?;
    photo(&mut app, "later.jpg")?;
    let later = told(&mut app, leaning(3, 4, 0.7))?;
    photo(&mut app, "again.jpg")?;
    let again = told(&mut app, face(3))?;

    let now = someones(&mut app)?;
    let of = |photo: i64| {
        now.iter()
            .find(|(one, _)| *one == photo)
            .map(|(_, who)| *who)
    };
    assert_ne!(of(wrong), Some(ada));
    assert_eq!(of(later), of(wrong));
    assert_eq!(of(again), Some(ada));
    Ok(())
}

#[test]
fn whom_a_person_joined_gets_the_later_pictures_of_both() -> acloud::Result<()> {
    let mut app = started()?;
    app.run(consent::give)?;
    photo(&mut app, "a.jpg")?;
    let one = told(&mut app, face(3))?;
    photo(&mut app, "b.jpg")?;
    let other = told(&mut app, leaning(3, 4, 0.95))?;
    let who = someones(&mut app)?;
    let find = |photo: i64| {
        who.iter()
            .find(|(id, _)| *id == photo)
            .map_or(0, |(_, who)| *who)
    };
    let (one, other) = (find(one), find(other));
    assert_ne!(one, other);

    app.run(|| people::join(one, other))?;
    for (name, by) in [("c.jpg", 0.0), ("d.jpg", 0.95)] {
        photo(&mut app, name)?;
        told(&mut app, leaning(3, 4, by))?;
    }

    assert!(someones(&mut app)?.iter().all(|(_, who)| *who == one));
    Ok(())
}

#[test]
fn many_pictures_wait_for_the_night_and_a_single_new_one_does_not() -> acloud::Result<()> {
    let mut app = started()?;
    app.stand_ins().set_time_zone("1", "Asia/Kolkata");
    photo(&mut app, "old.jpg")?;
    app.run(consent::give)?;
    let hour = hour_in(&mut app, "Asia/Kolkata")?;

    only_between(&mut app, hour + 2, hour + 5);
    assert!(app.run(looking::claim)?.is_none());
    let new = photo(&mut app, "new.jpg")?;
    assert!(app.run(looking::claim)?.is_none());
    app.run(|| statement(r#"UPDATE "photo" SET "single" = true"#).execute())?;
    assert_eq!(claimed(&mut app)?.photo, new);
    assert!(app.run(looking::claim)?.is_none());

    only_between(&mut app, hour - 1, hour + 2);
    assert!(app.run(looking::claim)?.is_some());
    Ok(())
}

#[test]
fn what_an_administrator_forbids_is_not_looked_at_and_gone_after_the_night() -> acloud::Result<()> {
    let mut app = started()?;
    photo(&mut app, "a.jpg")?;
    photo(&mut app, "b.jpg")?;
    app.run(consent::give)?;
    told(&mut app, face(3))?;
    let task = claimed(&mut app)?;

    app.set_setting("faces", SettingValue::Boolean(false));
    app.run(|| looking::keep(&task, vec![face(3)]))?;
    assert_eq!(held(&mut app)?, (1, 1));
    photo(&mut app, "c.jpg")?;
    assert!(app.run(looking::claim)?.is_none());
    assert!(app.run(consent::give).is_err());

    app.run_job("look_after", "")?;
    assert_eq!(held(&mut app)?, (0, 0));
    app.set_setting("faces", SettingValue::Boolean(true));
    assert!(app.run(looking::claim)?.is_none());
    Ok(())
}

#[test]
fn a_picture_that_broke_off_is_tried_once_more_every_night() -> acloud::Result<()> {
    let mut app = started()?;
    photo(&mut app, "a.jpg")?;
    app.run(consent::give)?;
    let again = |app: &mut TestApp| {
        app.run(|| statement(r#"UPDATE "looked" SET "due" = "due" - interval '1 hour'"#).execute())
    };
    for _ in 0..3 {
        claimed(&mut app)?;
        again(&mut app)?;
    }
    assert!(app.run(looking::claim)?.is_none());

    app.run_job("look_after", "")?;
    claimed(&mut app)?;
    again(&mut app)?;
    assert!(app.run(looking::claim)?.is_none());
    Ok(())
}

#[test]
fn a_new_picture_is_looked_at_without_anybody_asking() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().give_file("1", &trip, false);
    let input = acloud::serde_json::json!({ "folder": trip });
    app.visit(acloud::http::Method::Post, "/folders", &input);
    app.run(consent::give)?;
    let rest = |app: &mut TestApp| {
        app.run_workers()?;
        (0..4).try_for_each(|_| app.let_pass(std::time::Duration::from_secs(31)))?;
        let earlier = r#"UPDATE "source" SET "begun" = "begun" - interval '1 minute'"#;
        app.run(|| statement(earlier).execute()).map(|_| ())
    };
    rest(&mut app)?;

    let beach = include_bytes!("../tests/pictures/beach.jpg");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", beach);
    app.deliver_file_events()?;
    rest(&mut app)?;

    let looked = app.run(|| statement(r#"SELECT count(*) FROM "looked""#).one::<(i64,)>())?;
    assert_eq!(looked, Some((1,)));
    Ok(())
}

#[test]
fn a_turned_picture_keeps_the_name_and_who_was_taken_out() -> acloud::Result<()> {
    let mut app = started()?;
    app.run(consent::give)?;
    let first = photo(&mut app, "a.jpg")?;
    told(&mut app, face(3))?;
    let second = photo(&mut app, "b.jpg")?;
    told(&mut app, leaning(3, 4, 0.3))?;
    let named = r#"UPDATE "someone" SET "name" = 'Ada'"#;
    assert_eq!(app.run(|| statement(named).execute())?, 1);
    let ada = someones(&mut app)?[0].1;
    app.run(|| people::without(ada, &[second]))?;
    let before = someones(&mut app)?;
    assert_ne!(before[0].1, before[1].1);

    for (photo, by) in [(first, 0.0), (second, 0.3)] {
        let turned = r#"UPDATE "photo" SET "version" = '2' WHERE "id" = $1"#;
        app.run(|| statement(turned).bind(photo).execute())?;
        let mut seen = leaning(3, 4, by);
        (seen.left, seen.top) = (0.7, 0.6);
        assert_eq!(told(&mut app, seen)?, photo);
    }
    assert_eq!(someones(&mut app)?, before);
    let name = r#"SELECT "name" FROM "someone" WHERE "id" = $1"#;
    let name = app.run(|| statement(name).bind(ada).one::<(String,)>())?;
    assert_eq!(name, Some(("Ada".to_owned(),)));
    Ok(())
}

#[test]
fn a_picture_closed_to_its_person_is_not_looked_at() -> acloud::Result<()> {
    let mut app = started()?;
    app.run(consent::give)?;
    let file = photo(&mut app, "a.jpg")?;
    let task = claimed(&mut app)?;
    let folder = r#"SELECT "file" FROM "photo" WHERE "id" = $1"#;
    let closed = app.run(|| statement(folder).bind(file).one::<(String,)>())?;
    app.stand_ins().remove_file(&closed.unwrap_or_default().0);

    app.run(|| looking::keep(&task, vec![face(3)]))?;
    assert_eq!(held(&mut app)?, (0, 0));
    assert!(app.run(looking::claim)?.is_none());
    Ok(())
}
