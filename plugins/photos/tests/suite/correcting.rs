use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::kit::{BEACH, LATE_EVENING, PLAIN, act, id_of, names, pick, props, see, started, work};

const HILLS: &[u8] = include_bytes!("../pictures/hills.jpg");

struct Shelf {
    app: TestApp,
    file: String,
    id: i64,
}

fn shelf(name: &str, content: &[u8], writable: bool) -> acloud::Result<Shelf> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let file = app.stand_ins().add_file(Some(&trip), name, content);
    pick(&mut app, &trip)?;
    app.stand_ins().give_file("1", &trip, writable);
    let id = id_of(&see(&mut app, "/"), name);
    Ok(Shelf { app, file, id })
}

fn version_of(app: &mut TestApp) -> Value {
    see(app, "/")["cells"][0]["version"].clone()
}

fn correct(shelf: &mut Shelf, version: &Value, name: &str, content: &[u8]) -> Answer {
    let Shelf { app, id, .. } = shelf;
    app.stand_ins().attach(name, "image/jpeg", content);
    let address = format!("/photos/{id}/correct");
    app.visit(Method::Post, &address, &json!({ "version": version }))
}

fn is_done(answer: &Answer) -> bool {
    matches!(answer, Answer::Data(_))
}

#[test]
fn a_correction_is_a_new_version_and_the_old_one_stays() -> acloud::Result<()> {
    let mut shelf = shelf("a.jpg", BEACH, true)?;
    let marked = json!({ "ids": [shelf.id], "on": true });
    act(&mut shelf.app, "/favourite", &marked);
    let version = version_of(&mut shelf.app);

    let answer = correct(&mut shelf, &version, "a.jpg", HILLS);
    assert!(is_done(&answer), "{answer:?}");
    let told = props(answer)["version"].clone();
    work(&mut shelf.app)?;

    assert_eq!(
        shelf.app.stand_ins().file_versions(&shelf.file),
        [BEACH, HILLS]
    );
    let timeline = see(&mut shelf.app, "/favourites");
    assert_eq!(names(&timeline), ["a.jpg"]);
    assert_eq!(timeline["cells"][0]["version"], told);
    assert_eq!(timeline["cells"][0]["taken"], LATE_EVENING);
    let details = see(&mut shelf.app, &format!("/photos/{}", shelf.id));
    assert_eq!(details["width"], 480);
    Ok(())
}

#[test]
fn a_picture_changed_meanwhile_is_not_overwritten() -> acloud::Result<()> {
    let mut shelf = shelf("a.jpg", BEACH, true)?;
    let version = version_of(&mut shelf.app);
    shelf.app.stand_ins().write_file(&shelf.file, HILLS);
    let before = shelf.app.stand_ins().file_versions(&shelf.file);

    assert!(!is_done(&correct(&mut shelf, &version, "a.jpg", BEACH)));

    assert_eq!(shelf.app.stand_ins().file_versions(&shelf.file), before);
    Ok(())
}

#[test]
fn only_a_picture_of_the_same_kind_takes_the_place() -> acloud::Result<()> {
    let mut shelf = shelf("a.jpg", BEACH, true)?;
    let version = version_of(&mut shelf.app);

    for content in [PLAIN, b"\xff\xd8\xff nothing", b"", b"<svg/>"] {
        assert!(!is_done(&correct(&mut shelf, &version, "a.jpg", content)));
    }

    assert_eq!(shelf.app.stand_ins().file_versions(&shelf.file), [BEACH]);
    Ok(())
}

#[test]
fn who_may_only_read_is_not_offered_it_and_cannot_do_it() -> acloud::Result<()> {
    let mut shelf = shelf("a.jpg", BEACH, false)?;
    let version = version_of(&mut shelf.app);
    let sight = json!({ "start": 0, "most": 60, "lens": "all", "whole": [shelf.id], "w": "a1" });
    act(&mut shelf.app, "/sight", &sight);

    let timeline = see(&mut shelf.app, "/?w=a1");
    assert_eq!(timeline["whole"], json!([shelf.id]));
    assert_eq!(timeline["correctable"], json!([]));
    assert!(!is_done(&correct(&mut shelf, &version, "a.jpg", HILLS)));
    assert_eq!(shelf.app.stand_ins().file_versions(&shelf.file), [BEACH]);
    Ok(())
}

#[test]
fn it_is_offered_for_own_pictures_that_may_be_changed() -> acloud::Result<()> {
    for (name, content, offered) in [
        ("a.jpg", BEACH, true),
        ("a.png", PLAIN, true),
        ("a.mp4", crate::kit::CLIP, false),
    ] {
        let mut shelf = shelf(name, content, true)?;
        let sight =
            json!({ "start": 0, "most": 60, "lens": "all", "whole": [shelf.id], "w": "a1" });
        act(&mut shelf.app, "/sight", &sight);
        let found = see(&mut shelf.app, "/?w=a1")["correctable"].clone();
        assert_eq!(found == json!([shelf.id]), offered, "{name}");
    }
    Ok(())
}

#[test]
fn nobody_corrects_the_picture_of_somebody_else_or_learns_of_it() -> acloud::Result<()> {
    let mut shelf = shelf("a.jpg", BEACH, true)?;
    let version = version_of(&mut shelf.app);
    shelf.app.sign_in("2", "Ben");

    let others = correct(&mut shelf, &version, "a.jpg", HILLS);
    shelf.id = 999_999;
    let unknown = correct(&mut shelf, &version, "a.jpg", HILLS);

    assert!(!is_done(&others));
    assert_eq!(format!("{others:?}"), format!("{unknown:?}"));
    assert_eq!(shelf.app.stand_ins().file_versions(&shelf.file), [BEACH]);
    Ok(())
}
