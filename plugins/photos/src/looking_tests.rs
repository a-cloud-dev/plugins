use acloud::blobs;
use acloud::db::statement;
use acloud::testing::TestApp;

use crate::looking::{self, Seen, Task};
use crate::{consent, knowledge};

fn started() -> acloud::Result<TestApp> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("1", "Ada");
    Ok(app)
}

fn photo(app: &mut TestApp, name: &'static str) -> acloud::Result<i64> {
    app.run(|| {
        let made: Option<(i64,)> = statement(
            r#"INSERT INTO "photo" ("person", "file", "version", "name", "media_type", "size",
                   "state", "tries", "due", "taken", "width", "height", "seconds", "camera",
                   "lens", "exposure", "glance", "favourite", "archived", "title", "place", "place_de", "words",
                           "compared", "print", "sum")
               VALUES ('1', $1, '1', $1, 'image/jpeg', 9, 'read', 0, now(), 0, 9, 9, 0,
                   '', '', '', '', false, false, '', '', '', '', false, '', '') RETURNING "id""#,
        )
        .bind(name.to_owned())
        .one()?;
        Ok(made.unwrap_or_default().0)
    })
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
fn only_the_known_weights_are_taken() -> acloud::Result<()> {
    let mut app = started()?;

    let taken = app.run(|| {
        let mut upload = blobs::create("finder.bin", "application/octet-stream")?;
        upload.write(b"something else")?;
        knowledge::take(&upload.finish()?)
    });

    assert!(taken.is_err());
    assert!(!app.run(knowledge::is_whole)?);
    Ok(())
}
