use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::json;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use crate::kit::{BEACH, PLAIN, id_of, names, pick, see, started};

fn inside(app: &mut TestApp, folder: &str) -> acloud::Result<Vec<String>> {
    app.run(|| {
        let all = acloud::files::all(Some(folder))?;
        Ok(all.into_iter().map(|entry| entry.name).collect())
    })
}

#[test]
fn a_folder_shows_only_what_lies_in_it() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let home = app.stand_ins().add_folder(None, "Home");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&home), "plain.png", PLAIN);
    pick(&mut app, &trip)?;
    pick(&mut app, &home)?;
    let sources = see(&mut app, "/")["sources"].clone();
    let trip = id_of_source(&sources, "Trip");

    let shown = see(&mut app, &format!("/folders/{trip}"));
    assert_eq!(names(&shown), ["beach.jpg"]);
    assert_eq!(shown["folder"]["name"], "Trip");
    assert_eq!(shown["total"], 1);
    let chosen = app.visit(
        Method::Post,
        "/range",
        &json!({ "lens": "folder", "folder": trip, "from": 0, "to": 9 }),
    );
    let beach = id_of(&shown, "beach.jpg");
    assert_eq!(chosen, Answer::Data(format!("[{beach}]")));

    app.sign_in("2", "Ben");
    let foreign = app.visit(Method::Get, &format!("/folders/{trip}"), &json!({}));
    assert_eq!(foreign, Answer::NotFound);
    Ok(())
}

fn id_of_source(sources: &acloud::serde_json::Value, name: &str) -> i64 {
    let all = sources.as_array().cloned().unwrap_or_default();
    all.iter()
        .find(|one| one["name"] == name)
        .and_then(|one| one["id"].as_i64())
        .unwrap_or_default()
}

#[test]
fn a_picture_is_stored_once_and_never_over_another() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let best = app.stand_ins().add_folder(None, "Best");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&best), "beach.jpg", PLAIN);
    pick(&mut app, &trip)?;
    app.stand_ins().give_file("1", &best, true);
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");
    let address = format!("/photos/{beach}/store");
    let into = json!({ "folder": best });

    app.visit(Method::Post, &address, &into);
    assert_eq!(inside(&mut app, &best)?, ["beach (2).jpg", "beach.jpg"]);
    app.visit(Method::Post, &address, &into);
    assert_eq!(inside(&mut app, &best)?.len(), 2);
    Ok(())
}

#[test]
fn nobody_stores_a_picture_they_may_not_see() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    pick(&mut app, &trip)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");

    let own = app.stand_ins().add_folder(None, "Own");
    app.stand_ins()
        .share_file(&own, Grantee::User("2".to_owned()), true);
    app.stand_ins().give_file("2", &own, true);
    app.sign_in("2", "Ben");
    let address = format!("/photos/{beach}/store");
    let answer = app.visit(Method::Post, &address, &json!({ "folder": own }));
    assert_eq!(answer, Answer::NotFound);
    assert!(inside(&mut app, &own)?.is_empty());
    Ok(())
}
