use acloud::db::statement;
use acloud::events::platform;
use acloud::farewell::GivenTo;
use acloud::host::SettingValue;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

use crate::kit::{BEACH, PLAIN, act, id_of, names, pick, see, started};

#[path = "../../../../kit/marked.rs"]
mod marked;

const TABLES: [&str; 5] = ["face", "someone", "looked", "consent", "apart"];

fn traits(at: usize) -> Vec<u8> {
    let part = |place| if place == at { i16::MAX } else { 0 };
    (0..128)
        .flat_map(|place| part(place).to_le_bytes())
        .collect()
}

pub fn seen(app: &mut TestApp, owner: &str, name: &str, photos: &[i64], at: usize) -> i64 {
    let made = app.run(|| {
        let made: Option<(i64,)> = statement(
            r#"INSERT INTO "someone" ("owner", "name", "hidden", "count", "middle")
               VALUES ($1, $2, false, $3, $4) RETURNING "id""#,
        )
        .bind(owner.to_owned())
        .bind(name.to_owned())
        .bind(i64::try_from(photos.len()).unwrap_or_default())
        .bind(traits(at))
        .one()?;
        let (id,) = made.unwrap_or_default();
        for photo in photos {
            statement(
                r#"INSERT INTO "face" ("photo", "someone", "left", "top", "width", "height", "traits")
                   VALUES ($1, $2, 0.1, 0.1, 0.2, 0.2, $3)"#,
            )
            .bind(*photo)
            .bind(id)
            .bind(traits(at))
            .execute()?;
        }
        Ok(id)
    });
    made.unwrap_or_else(|error| panic!("nobody was made: {error}"))
}

fn counts(app: &mut TestApp) -> Vec<i64> {
    TABLES
        .iter()
        .map(|table| {
            let sql = match *table {
                "face" => r#"SELECT count(*) FROM "face""#,
                "someone" => r#"SELECT count(*) FROM "someone""#,
                "looked" => r#"SELECT count(*) FROM "looked""#,
                "consent" => r#"SELECT count(*) FROM "consent""#,
                _ => r#"SELECT count(*) FROM "apart""#,
            };
            let count = app.run(|| statement(sql).one::<(i64,)>());
            count.ok().flatten().unwrap_or((-1,)).0
        })
        .collect()
}

fn trip(app: &mut TestApp) -> acloud::Result<(String, i64, i64)> {
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&trip), "plain.png", PLAIN);
    pick(app, &trip)?;
    let all = see(app, "/");
    Ok((trip, id_of(&all, "beach.jpg"), id_of(&all, "plain.png")))
}

fn people(app: &mut TestApp) -> Vec<String> {
    let shown = see(app, "/people")["people"].clone();
    let shown = shown.as_array().cloned().unwrap_or_default();
    let name = |one: &Value| one["name"].as_str().unwrap_or_default().to_owned();
    shown.iter().map(name).collect()
}

#[test]
fn nothing_is_looked_for_until_a_person_switches_it_on() -> acloud::Result<()> {
    let mut app = started()?;
    trip(&mut app)?;

    let shown = see(&mut app, "/people");
    assert_eq!(
        (&shown["on"], &shown["people"]),
        (&json!(false), &json!([]))
    );
    assert_eq!(counts(&mut app), [0; 5]);
    app.run_job("look_after", "")?;
    crate::kit::work(&mut app)?;
    assert_eq!(counts(&mut app), [0; 5]);
    act(&mut app, "/people/on", &json!({}));
    assert_eq!(see(&mut app, "/people")["on"], true);
    app.sign_in("2", "Ben");
    assert_eq!(see(&mut app, "/people")["on"], false);
    Ok(())
}

#[test]
fn switching_off_deletes_everything_about_faces_at_once_and_only_ones_own() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, plain) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    let ada = seen(&mut app, "1", "Ada", &[beach], 1);
    let bea = seen(&mut app, "1", "Bea", &[plain], 2);
    act(
        &mut app,
        "/people/same",
        &json!({ "one": ada, "other": bea, "same": false }),
    );
    app.run(|| {
        statement(r#"INSERT INTO "looked" ("photo", "version", "tries") VALUES ($1, '1', 1)"#)
            .bind(beach)
            .execute()
    })?;
    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), false);
    app.sign_in("2", "Ben");
    app.stand_ins().give_file("2", &folder, false);
    act(&mut app, "/folders", &json!({ "folder": folder }));
    crate::kit::work(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    let own = id_of(&see(&mut app, "/"), "beach.jpg");
    seen(&mut app, "2", "Mum", &[own], 1);

    app.sign_in("1", "Ada");
    act(&mut app, "/people/off", &json!({}));

    assert_eq!(counts(&mut app), [1, 1, 0, 1, 0]);
    assert_eq!(see(&mut app, "/people")["people"], json!([]));
    assert_eq!(see(&mut app, "/")["total"], 2);
    app.sign_in("2", "Ben");
    assert_eq!(people(&mut app), ["Mum"]);
    Ok(())
}

#[test]
fn faces_and_names_stay_with_the_person_who_gave_them() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, plain) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    let ada = seen(&mut app, "1", "Ada", &[beach], 1);
    let bea = seen(&mut app, "1", "Bea", &[plain], 2);
    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), false);

    app.sign_in("2", "Ben");
    act(&mut app, "/people/on", &json!({}));
    assert_eq!(people(&mut app), Vec::<String>::new());
    let photos = [beach, plain];
    let range = json!({ "lens": "person", "album": null, "someone": ada, "from": 0, "to": 9 });
    let Answer::Data(found) = app.visit(Method::Post, "/range", &range) else {
        panic!("no range");
    };
    assert_eq!(found, "[]");
    for (method, address, input) in [
        (Method::Get, "/people/{id}?w=a1", json!({})),
        (Method::Post, "/people/{id}/name", json!({ "name": "X" })),
        (Method::Post, "/people/{id}/hide", json!({ "on": true })),
        (Method::Post, "/people/{id}/join", json!({ "other": bea })),
        (
            Method::Post,
            "/people/{id}/without",
            json!({ "ids": photos }),
        ),
    ] {
        let at = |id: i64| address.replace("{id}", &id.to_string());
        let real = app.visit(method, &at(ada), &input);
        let none = app.visit(method, &at(999_999), &input);
        assert_eq!(real, none, "{address}");
        assert_eq!(real, Answer::NotFound, "{address}");
    }
    for same in [true, false] {
        let answered = json!({ "one": ada, "other": bea, "same": same });
        let real = app.visit(Method::Post, "/people/same", &answered);
        assert_eq!(real, Answer::NotFound);
    }

    app.sign_in("1", "Ada");
    assert_eq!(people(&mut app), ["Ada", "Bea"]);
    Ok(())
}

#[test]
fn a_person_is_named_joined_hidden_and_loses_a_wrong_picture_for_good() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, plain) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    let ada = seen(&mut app, "1", "", &[beach], 1);
    let same = seen(&mut app, "1", "", &[plain], 1);

    act(
        &mut app,
        &format!("/people/{ada}/name"),
        &json!({ "name": " Ada " }),
    );
    act(
        &mut app,
        &format!("/people/{ada}/join"),
        &json!({ "other": same }),
    );
    let shown = see(&mut app, &format!("/people/{ada}"));
    assert_eq!(
        (&shown["total"], &shown["person"]["name"]),
        (&json!(2), &json!("Ada"))
    );

    let wrong = json!({ "ids": [plain] });
    act(&mut app, &format!("/people/{ada}/without"), &wrong);
    let shown = see(&mut app, &format!("/people/{ada}"));
    assert_eq!(names(&shown), ["beach.jpg"]);
    assert_eq!(see(&mut app, "/people")["alike"], Value::Null);
    let everybody = see(&mut app, "/people/everybody")["people"].clone();
    assert_eq!(everybody.as_array().map(Vec::len), Some(2));

    act(
        &mut app,
        &format!("/people/{ada}/hide"),
        &json!({ "on": true }),
    );
    assert_eq!(people(&mut app), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_folder_taken_back_hides_its_faces() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    seen(&mut app, "1", "Ada", &[beach], 1);
    app.stand_ins().take_back_file("1", &folder);
    assert_eq!(people(&mut app), Vec::<String>::new());

    app.deliver_file_events()?;
    assert_eq!(people(&mut app), Vec::<String>::new());
    Ok(())
}

#[test]
fn whoever_leaves_a_cloud_leaves_no_face_behind() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, _) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    seen(&mut app, "1", "Ada", &[beach], 1);

    app.stand_ins().remove_person("1", GivenTo::Nobody);
    app.deliver(platform::PERSON_REMOVED, "1")?;

    assert_eq!(counts(&mut app), [0; 5]);
    Ok(())
}

#[test]
fn readers_of_an_album_learn_nothing_of_faces_in_it() -> acloud::Result<()> {
    let mut app = started()?;
    let (folder, beach, _) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    seen(&mut app, "1", "Secret name", &[beach], 1);
    act(
        &mut app,
        "/albums",
        &json!({ "name": "Summer", "ids": [beach] }),
    );
    let album = see(&mut app, "/")["albums"][0]["id"]
        .as_i64()
        .unwrap_or_default();
    let to = json!({ "party": "user:2", "role": "view" });
    act(&mut app, &format!("/albums/{album}/shares"), &to);
    app.stand_ins()
        .share_file(&folder, Grantee::User("2".to_owned()), false);

    app.sign_in("2", "Ben");
    for address in [format!("/albums/{album}"), format!("/photos/{beach}")] {
        let shown = see(&mut app, &address).to_string();
        assert!(shown.contains("beach.jpg"));
        assert!(!shown.contains("Secret name"), "{address}");
    }
    Ok(())
}

#[test]
fn where_an_administrator_forbids_faces_there_is_no_trace_of_them() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, _) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    let ada = seen(&mut app, "1", "Secret name", &[beach], 1);
    assert_eq!(see(&mut app, "/search?q=secret")["total"], 1);

    app.set_setting("faces", SettingValue::Boolean(false));

    let range = json!({ "lens": "person", "album": null, "someone": ada, "from": 0, "to": 9 });
    let on = json!({});
    let named = format!("/people/{ada}");
    for (method, address, input) in [
        (Method::Get, "/people?w=a1", &on),
        (Method::Get, named.as_str(), &on),
        (Method::Post, "/people/on", &on),
        (Method::Post, "/range", &range),
    ] {
        let answer = crate::kit::answered(&mut app, method, address, input);
        assert_eq!(answer, Answer::NotFound, "{address}");
    }
    assert_eq!(see(&mut app, "/search?q=secret")["total"], 0);
    for address in ["/", "/map", "/duplicates"] {
        assert_eq!(see(&mut app, address)["faces"], false, "{address}");
    }
    Ok(())
}

#[test]
fn an_assistant_and_the_search_of_the_cloud_learn_no_names() -> acloud::Result<()> {
    let mut app = started()?;
    let (_, beach, _) = trip(&mut app)?;
    act(&mut app, "/people/on", &json!({}));
    let ada = seen(&mut app, "1", "Secret", &[beach], 1);
    act(
        &mut app,
        &format!("/people/{ada}/name"),
        &json!({ "name": "Secret name" }),
    );
    act(
        &mut app,
        "/albums",
        &json!({ "name": "Summer", "ids": [beach] }),
    );

    assert_eq!(
        app.run(|| acloud::search::find("Summer", None, 10))?.len(),
        1
    );
    assert_eq!(
        app.run(|| acloud::search::find("Secret", None, 10))?.len(),
        0
    );
    Ok(())
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() -> acloud::Result<()> {
    let mut app = started()?;
    marked::all_marked_rows_go(&mut app, ["2", "3"], &marked::Apart::default(), |app| {
        app.stand_ins().remove_person("2", GivenTo::Nobody);
        app.deliver(platform::PERSON_REMOVED, "2")
            .expect("it is heard");
        app.run_jobs().expect("the jobs run");
    })?;
    Ok(())
}
