use acloud::events::platform;
use acloud::farewell::GivenTo;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;
use acloud::sharing::Grantee;

use crate::kit::{BEACH, PLAIN, act, id_of, names, pick, see, started};

#[test]
fn nobody_sees_the_pictures_of_somebody_else() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");

    app.sign_in("2", "Ben");
    let timeline = see(&mut app, "/");
    assert_eq!(timeline["days"], json!([]));
    assert_eq!(timeline["total"], 0);
    assert_eq!(timeline["work"]["waiting"], 0);
    assert_eq!(timeline["sources"], json!([]));
    let photo = app.visit(Method::Get, &format!("/photos/{beach}"), &json!({}));
    let nothing = app.visit(Method::Get, "/photos/999999", &json!({}));
    assert_eq!(photo, nothing);
    assert_eq!(photo, Answer::NotFound);
    let refused = app.visit(Method::Post, "/folders", &json!({ "folder": trip }));
    assert!(!matches!(refused, Answer::Redirect(_)));
    app.visit(
        Method::Post,
        "/hide",
        &json!({ "ids": [beach], "on": true }),
    );

    app.sign_in("1", "Ada");
    assert_eq!(names(&see(&mut app, "/")), ["beach.jpg"]);
    Ok(())
}

#[test]
fn a_folder_taken_back_leaves_nothing_behind() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    app.deliver_file_events()?;

    app.stand_ins().take_back_file("1", &trip);
    app.deliver_file_events()?;

    let timeline = see(&mut app, "/");
    assert_eq!(timeline["days"], json!([]));
    assert_eq!(timeline["cells"], json!([]));
    assert_eq!(timeline["sources"], json!([]));
    Ok(())
}

#[test]
fn a_folder_two_people_share_shows_each_only_what_they_may_see() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().set_owner(&trip, "2");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins()
        .share_file(&trip, Grantee::User("1".to_owned()), false);
    pick(&mut app, &trip)?;
    app.sign_in("2", "Ben");
    app.stand_ins().give_file("2", &trip, false);
    crate::kit::act(&mut app, "/folders", &json!({ "folder": trip }));
    crate::kit::work(&mut app)?;
    assert_eq!(names(&see(&mut app, "/")), ["beach.jpg"]);

    app.stand_ins().set_owner(&trip, "1");
    app.deliver_file_events()?;
    app.stand_ins().add_file(Some(&trip), "secret.png", PLAIN);
    app.deliver_file_events()?;
    crate::kit::work(&mut app)?;

    let timeline = see(&mut app, "/");
    assert_eq!(names(&timeline), Vec::<String>::new());
    assert_eq!(timeline["total"], 0);
    app.sign_in("1", "Ada");
    assert_eq!(see(&mut app, "/")["total"], 2);
    Ok(())
}

#[test]
fn whoever_leaves_takes_everything_along() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;

    app.stand_ins().remove_person("1", GivenTo::Nobody);
    app.deliver(platform::PERSON_REMOVED, "1")?;

    let timeline = see(&mut app, "/");
    assert_eq!(timeline["total"], 0);
    assert_eq!(timeline["sources"], json!([]));
    Ok(())
}

#[test]
fn asking_for_the_whole_picture_of_somebody_else_gives_nothing() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");
    let ask = json!({ "start": 0, "most": 50, "lens": "all", "whole": [beach, 999], "w": "a1" });

    act(&mut app, "/sight", &ask);
    assert_eq!(see(&mut app, "/?w=a1")["whole"], json!([beach]));

    app.sign_in("2", "Bo");
    act(&mut app, "/sight", &ask);
    assert_eq!(see(&mut app, "/?w=a1")["whole"], json!([]));
    Ok(())
}
