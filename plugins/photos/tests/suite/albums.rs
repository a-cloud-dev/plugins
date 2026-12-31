use acloud::events::platform;
use acloud::farewell::GivenTo;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::prelude::Json;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use crate::kit::{BEACH, PLAIN, act, id_of, names, pick, see, started};

fn trip(app: &mut TestApp) -> acloud::Result<(String, i64, i64)> {
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&trip), "plain.png", PLAIN);
    pick(app, &trip)?;
    let timeline = see(app, "/");
    Ok((
        trip,
        id_of(&timeline, "beach.jpg"),
        id_of(&timeline, "plain.png"),
    ))
}

fn album_of(app: &mut TestApp, name: &str, ids: &[i64]) -> i64 {
    act(app, "/albums", &json!({ "name": name, "ids": ids }));
    let albums = see(app, "/")["albums"].clone();
    let all = albums.as_array().cloned().unwrap_or_default();
    let made = all.iter().find(|album| album["name"] == name);
    made.and_then(|album| album["id"].as_i64())
        .unwrap_or_default()
}

pub fn share(app: &mut TestApp, album: i64, person: &str, role: &str) {
    let to = json!({ "party": format!("user:{person}"), "role": role });
    act(app, &format!("/albums/{album}/shares"), &to);
}

fn is_refused(answer: &Answer) -> bool {
    !matches!(
        answer,
        Answer::Page(_) | Answer::Data(_) | Answer::Done | Answer::Redirect(_)
    )
}

#[test]
fn an_album_holds_pictures_and_leaves_the_timeline_as_it_is() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, plain) = trip(&mut app)?;

    let album = album_of(&mut app, "Summer", &[beach]);
    act(
        &mut app,
        &format!("/albums/{album}/pictures"),
        &json!({ "ids": [beach, plain] }),
    );
    let shown = see(&mut app, &format!("/albums/{album}"));
    assert_eq!(shown["total"], 2);
    assert_eq!(shown["album"]["name"], "Summer");
    act(
        &mut app,
        &format!("/albums/{album}/without"),
        &json!({ "ids": [plain] }),
    );
    assert_eq!(
        names(&see(&mut app, &format!("/albums/{album}"))),
        ["beach.jpg"]
    );

    app.visit(Method::Delete, &format!("/albums/{album}"), &json!({}));
    assert_eq!(see(&mut app, "/")["albums"], json!([]));
    assert_eq!(see(&mut app, "/")["total"], 2);
    Ok(())
}

#[test]
fn a_shared_album_says_nothing_of_files_its_reader_may_not_open() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = trip(&mut app)?;
    act(
        &mut app,
        "/favourite",
        &json!({ "ids": [beach], "on": true }),
    );
    let album = album_of(&mut app, "Summer", &[beach]);
    share(&mut app, album, "2", "view");

    app.sign_in("2", "Ben");
    let address = format!("/albums/{album}");
    let shown = see(&mut app, &address);
    assert_eq!(shown["album"]["name"], "Summer");
    for (field, nothing) in [
        ("days", json!([])),
        ("cells", json!([])),
        ("total", json!(0)),
        ("whole", json!([])),
    ] {
        assert_eq!(shown[field], nothing, "{field}");
    }
    let photo = crate::kit::opened(&mut app, &format!("/photos/{beach}"));
    assert_eq!(photo, Answer::NotFound);
    let asked = json!({ "lens": "album", "album": album, "from": 0, "to": 9 });
    let Answer::Data(range) = app.visit(Method::Post, "/range", &asked) else {
        panic!("no range");
    };
    assert_eq!(range, "[]");
    let Answer::Data(named) = app.visit(Method::Post, "/named", &json!({ "ids": [beach] })) else {
        panic!("no names");
    };
    assert_eq!(named, "[]");

    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), false);
    let shown = see(&mut app, &address);
    assert_eq!(names(&shown), ["beach.jpg"]);
    assert_eq!(shown["cells"][0]["favourite"], false);
    let photo = see(&mut app, &format!("/photos/{beach}"));
    assert_eq!(photo["favourite"], false);
    Ok(())
}

#[test]
fn a_single_file_shared_with_a_reader_shows_only_that_one() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, plain) = trip(&mut app)?;
    let album = album_of(&mut app, "Summer", &[beach, plain]);
    share(&mut app, album, "2", "view");
    let file = see(&mut app, "/")["cells"][0]["file"].clone();
    let name = names(&see(&mut app, "/"))[0].clone();
    app.stand_ins().share_file(
        file.as_str().unwrap_or_default(),
        Grantee::User("2".to_owned()),
        false,
    );

    app.sign_in("2", "Ben");
    let shown = see(&mut app, &format!("/albums/{album}"));
    assert_eq!(names(&shown), [name]);
    assert_eq!(shown["total"], 1);
    Ok(())
}

#[test]
fn a_stranger_cannot_tell_an_album_from_nothing() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, _) = trip(&mut app)?;
    let album = album_of(&mut app, "Secret surprise", &[beach]);

    app.sign_in("2", "Ben");
    assert_eq!(see(&mut app, "/")["albums"], json!([]));
    for (method, address, input) in [
        (Method::Get, "/albums/{id}?w=a1", json!({})),
        (Method::Put, "/albums/{id}", json!({ "name": "Mine" })),
        (Method::Delete, "/albums/{id}", json!({})),
        (Method::Get, "/albums/{id}/shares", json!({})),
        (Method::Post, "/albums/{id}/pictures", json!({ "ids": [] })),
        (
            Method::Post,
            "/albums/{id}/without",
            json!({ "ids": [beach] }),
        ),
        (Method::Post, "/albums/{id}/leave", json!({})),
        (
            Method::Post,
            "/albums/{id}/shares",
            json!({ "party": "user:2", "role": "view" }),
        ),
    ] {
        let at = |id: i64| address.replace("{id}", &id.to_string());
        let real = app.visit(method, &at(album), &input);
        let none = app.visit(method, &at(999_999), &input);
        assert_eq!(real, none, "{address}");
        assert!(is_refused(&real), "{address}: {real:?}");
    }
    Ok(())
}

#[test]
fn a_reader_changes_nothing_and_an_editor_adds_only_what_is_theirs() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, plain) = trip(&mut app)?;
    let album = album_of(&mut app, "Summer", &[beach]);
    share(&mut app, album, "2", "view");
    let pictures = format!("/albums/{album}/pictures");

    app.sign_in("2", "Ben");
    let refused = app.visit(Method::Post, &pictures, &json!({ "ids": [plain] }));
    assert!(is_refused(&refused), "{refused:?}");

    app.sign_in("1", "Ada");
    share(&mut app, album, "2", "edit");
    app.sign_in("2", "Ben");
    act(&mut app, &pictures, &json!({ "ids": [plain] }));
    let refused = app.visit(
        Method::Post,
        &format!("/albums/{album}/shares"),
        &json!({ "party": "everyone:", "role": "view" }),
    );
    assert!(is_refused(&refused), "{refused:?}");

    app.sign_in("1", "Ada");
    let shown = see(&mut app, &format!("/albums/{album}"));
    assert_eq!(names(&shown), ["beach.jpg"]);
    Ok(())
}

#[test]
fn who_leaves_an_album_or_is_taken_out_no_longer_sees_it() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, _) = trip(&mut app)?;
    let album = album_of(&mut app, "Summer", &[beach]);
    share(&mut app, album, "2", "view");
    app.sign_in("2", "Ben");
    act(&mut app, &format!("/albums/{album}/leave"), &json!({}));
    assert_eq!(see(&mut app, "/")["albums"], json!([]));

    app.sign_in("1", "Ada");
    share(&mut app, album, "2", "view");
    let shares: Value = see(&mut app, &format!("/albums/{album}/shares"));
    let share = shares[0]["id"].as_i64().unwrap_or_default();
    app.visit(
        Method::Delete,
        &format!("/albums/{album}/shares/{share}"),
        &json!({}),
    );
    app.sign_in("2", "Ben");
    let gone = crate::kit::opened(&mut app, &format!("/albums/{album}"));
    assert_eq!(gone, Answer::NotFound);
    Ok(())
}

#[test]
fn a_folder_taken_out_takes_its_pictures_out_of_every_album() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = trip(&mut app)?;
    let album = album_of(&mut app, "Summer", &[beach]);
    share(&mut app, album, "2", "view");
    app.stand_ins().take_back_file("1", &folder);
    app.deliver_file_events()?;

    let shown = see(&mut app, &format!("/albums/{album}"));
    assert_eq!(shown["total"], 0);
    Ok(())
}

#[test]
fn a_file_closed_to_a_reader_stays_unknown_though_the_folder_is_shared() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = trip(&mut app)?;
    let closed = app.stand_ins().add_folder(None, "Closed");
    app.stand_ins()
        .add_file(Some(&closed), "surprise.png", PLAIN);
    pick(&mut app, &closed)?;
    let surprise = id_of(&see(&mut app, "/"), "surprise.png");
    app.run(|| {
        acloud::db::statement(
            r#"INSERT INTO "within" ("photo", "source", "round")
               SELECT $1, "id", "round" FROM "source" WHERE "folder" = $2"#,
        )
        .bind(surprise)
        .bind(folder.clone())
        .execute()
    })?;
    let album = album_of(&mut app, "Summer", &[beach, surprise]);
    share(&mut app, album, "2", "view");
    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), false);

    app.sign_in("2", "Ben");
    let shown = see(&mut app, &format!("/albums/{album}"));
    assert_eq!(names(&shown), ["beach.jpg"]);
    assert_eq!(shown["total"], 1);
    assert_eq!(shown["more"], false);
    assert_eq!(shown["days"].as_array().map(Vec::len), Some(2));
    let photo = crate::kit::opened(&mut app, &format!("/photos/{surprise}"));
    assert_eq!(photo, Answer::NotFound);
    Ok(())
}

#[test]
fn who_shares_an_album_is_told_the_folders_of_its_pictures() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = trip(&mut app)?;
    let album = album_of(&mut app, "Summer", &[beach]);
    share(&mut app, album, "2", "edit");

    let address = format!("/albums/{album}/folders");
    assert_eq!(
        see(&mut app, &address),
        json!([{ "id": folder, "name": "Trip" }])
    );
    app.sign_in("2", "Ben");
    assert!(is_refused(&crate::kit::opened(&mut app, &address)));
    Ok(())
}

#[test]
fn an_album_outlives_its_owner_only_for_those_who_have_it() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = trip(&mut app)?;
    let shared = album_of(&mut app, "Summer", &[beach]);
    album_of(&mut app, "Alone", &[beach]);
    share(&mut app, shared, "2", "edit");
    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), false);
    app.stand_ins().give_file("2", &folder, false);
    app.sign_in("2", "Ben");
    act(&mut app, "/folders", &json!({ "folder": folder }));
    crate::kit::work(&mut app)?;
    let own = id_of(&see(&mut app, "/"), "plain.png");
    let pictures = format!("/albums/{shared}/pictures");
    act(&mut app, &pictures, &json!({ "ids": [own] }));

    app.stand_ins().remove_person("1", GivenTo::Nobody);
    app.deliver(platform::PERSON_REMOVED, "1")?;

    let shown = see(&mut app, &format!("/albums/{shared}"));
    assert_eq!(names(&shown), ["plain.png"]);
    let left =
        app.run(|| acloud::db::statement(r#"SELECT count(*) FROM "album""#).one::<(i64,)>())?;
    assert_eq!(left, Some((1,)));
    Ok(())
}

#[test]
fn more_albums_than_one_transaction_holds_go_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    let made: Vec<(i64,)> = app.run(|| {
        acloud::db::statement(
            r#"INSERT INTO "album" ("owner", "name") SELECT '1', 'Trip ' || "at"
               FROM jsonb_array_elements_text($1::jsonb) AS "at" RETURNING "id""#,
        )
        .bind(Json((1..=2_300).collect::<Vec<i64>>()))
        .rows()
    })?;
    app.run(|| {
        made.iter().try_for_each(|(album,)| {
            acloud::sharing::Resource::new("photos", "album", album.to_string()).register()
        })
    })?;
    app.stand_ins().remove_person("1", GivenTo::Nobody);
    let mut tries = 1;
    while let Err(why) = app.deliver(platform::PERSON_REMOVED, "1") {
        assert!(tries < 10, "it never ends: {why}");
        tries += 1;
    }
    assert!(tries > 1, "one delivery was enough");
    let left =
        app.run(|| acloud::db::statement(r#"SELECT count(*) FROM "album""#).one::<(i64,)>())?;
    assert_eq!(left, Some((0,)));
    Ok(())
}
