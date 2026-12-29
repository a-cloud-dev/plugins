use crate::kit::{BEACH, CLIP, LATE_EVENING, PLAIN, names, pick, see, started, work};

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
