use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::kit::{BEACH, PLAIN, act, id_of, names, opened, pick, see, started};

const WORLD: [f64; 5] = [-85.0, -180.0, 85.0, 180.0, 1.0];
const VIENNA: [f64; 5] = [48.0, 16.0, 48.4, 16.8, 10.0];

fn moved([south, west, north, east, zoom]: [f64; 5]) -> Value {
    json!({ "frame": { "south": south, "west": west, "north": north, "east": east, "zoom": zoom }, "w": "m1" })
}

fn map(app: &mut TestApp, frame: [f64; 5]) -> Value {
    let answer = app.visit(Method::Post, "/map", &moved(frame));
    assert_eq!(answer, Answer::Redirect("/map?w=m1".to_owned()));
    see(app, "/map?w=m1")
}

fn counts(map: &Value) -> Vec<i64> {
    let spots = map["spots"].as_array().cloned().unwrap_or_default();
    let count = |spot: &Value| spot["count"].as_i64().unwrap_or_default();
    spots.iter().map(count).collect()
}

fn place(app: &mut TestApp, name: &'static str, at: (f64, f64)) -> acloud::Result<()> {
    app.run(|| {
        statement(r#"UPDATE "photo" SET "latitude" = $1, "longitude" = $2 WHERE "name" = $3"#)
            .bind(at.0)
            .bind(at.1)
            .bind(name.to_owned())
            .execute()
    })?;
    Ok(())
}

fn filled(app: &mut TestApp) -> acloud::Result<String> {
    let trip = app.stand_ins().add_folder(None, "Trip");
    for (name, content) in [
        ("beach.jpg", BEACH),
        ("near.png", PLAIN),
        ("rome.png", PLAIN),
        ("nowhere.png", PLAIN),
    ] {
        app.stand_ins().add_file(Some(&trip), name, content);
    }
    pick(app, &trip)?;
    place(app, "near.png", (48.25, 16.5))?;
    place(app, "rome.png", (41.9, 12.5))?;
    Ok(trip)
}

#[test]
fn from_afar_pictures_stand_together_and_part_when_one_comes_closer() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;

    let first = see(&mut app, "/map");
    assert_eq!(first["frame"], Value::Null);
    assert_eq!(first["all"]["south"], 41.9);
    assert_eq!(first["all"]["north"], 48.25);
    assert_eq!(
        (first["here"].as_i64(), first["unplaced"].as_i64()),
        (Some(0), Some(1))
    );

    let afar = map(&mut app, WORLD);
    assert_eq!(counts(&afar), [3]);
    assert_eq!(afar["spots"][0]["south"], 41.9);
    assert_eq!(afar["towns"], json!([]));

    let near = map(&mut app, VIENNA);
    assert_eq!(counts(&near), [1, 1]);
    assert_eq!(near["here"], 2);
    assert_eq!(near["towns"][0]["german"], "Wien");
    assert_eq!(near["frame"]["zoom"], 10.0);
    Ok(())
}

#[test]
fn the_pictures_of_a_part_are_a_timeline_of_their_own() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;

    let shown = see(&mut app, "/map/pictures?area=48,16,48.4,16.8");
    let mut found = names(&shown);
    found.sort();
    assert_eq!(found, ["beach.jpg", "near.png"]);
    assert_eq!(shown["total"], 2);
    assert_eq!(
        shown["around"]["german"],
        "Wien, Bundesland Wien, Österreich"
    );
    let world = see(&mut app, "/map/pictures?area=-85,-180,85,180");
    assert_eq!(
        (world["total"].clone(), world["around"].clone()),
        (json!(3), Value::Null)
    );
    let sight = json!({ "start": 0, "most": 60, "lens": "area", "query": "48,16,48.4,16.8", "whole": [], "w": "a1" });
    assert_eq!(
        app.visit(Method::Post, "/sight", &sight),
        Answer::Redirect("/map/pictures?area=48,16,48.4,16.8&w=a1".to_owned())
    );
    let range = json!({ "lens": "area", "query": "48,16,48.4,16.8", "from": 0, "to": 1 });
    let chosen = app.visit(Method::Post, "/range", &range);
    assert!(matches!(chosen, Answer::Data(ids) if ids.matches(',').count() == 0 && ids.len() > 2));
    Ok(())
}

#[test]
fn what_is_no_part_of_the_world_is_refused() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;

    for area in ["", "1,2,3", "NaN,1,2,3", "9,0,1,5", "a,b,c,d", "1,2,3,4,5"] {
        let answer = opened(&mut app, &format!("/map/pictures?area={area}"));
        assert_eq!(answer, Answer::NotFound, "{area}");
    }
    let upside_down = moved([9.0, 0.0, 1.0, 5.0, 3.0]);
    let answer = app.visit(Method::Post, "/map", &upside_down);
    assert!(!matches!(answer, Answer::Redirect(_)), "{answer:?}");
    let far = map(&mut app, [-900.0, -900.0, 900.0, 900.0, 99.0]);
    assert_eq!(far["frame"]["east"], 180.0);
    assert_eq!(far["frame"]["zoom"], 18.0);
    Ok(())
}

#[test]
fn an_archived_picture_leaves_the_map() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;
    let rome = id_of(&see(&mut app, "/"), "rome.png");
    act(&mut app, "/hide", &json!({ "ids": [rome], "on": true }));

    assert_eq!(counts(&map(&mut app, WORLD)), [2]);
    assert_eq!(see(&mut app, "/map/pictures?area=41,12,42,13")["total"], 0);
    assert_eq!(see(&mut app, &format!("/photos/{rome}"))["mapped"], false);
    Ok(())
}

#[test]
fn a_picture_leads_to_its_place_on_the_map() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;
    let timeline = see(&mut app, "/");
    let (rome, nowhere) = (
        id_of(&timeline, "rome.png"),
        id_of(&timeline, "nowhere.png"),
    );

    let shown = see(&mut app, &format!("/map?photo={rome}"));
    assert_eq!(
        (shown["all"]["south"].clone(), shown["all"]["north"].clone()),
        (json!(41.9), json!(41.9))
    );
    assert_eq!(see(&mut app, &format!("/photos/{rome}"))["mapped"], true);
    assert_eq!(
        see(&mut app, &format!("/photos/{nowhere}"))["mapped"],
        false
    );
    Ok(())
}

#[test]
fn nobody_learns_where_somebody_else_was() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = filled(&mut app)?;
    let rome = id_of(&see(&mut app, "/"), "rome.png");
    map(&mut app, VIENNA);

    app.sign_in("2", "Ben");
    let first = see(&mut app, "/map?w=m1");
    assert_eq!(first["frame"], Value::Null);
    for address in ["/map".to_owned(), format!("/map?photo={rome}")] {
        let shown = see(&mut app, &address);
        assert_eq!(shown["all"], Value::Null, "{address}");
        assert_eq!(
            (shown["here"].as_i64(), shown["unplaced"].as_i64()),
            (Some(0), Some(0))
        );
    }
    assert!(counts(&map(&mut app, WORLD)).is_empty());
    let area = see(&mut app, "/map/pictures?area=48,16,48.4,16.8");
    assert_eq!(
        (area["total"].clone(), area["around"].clone()),
        (json!(0), Value::Null)
    );

    app.sign_in("1", "Ada");
    app.stand_ins().take_back_file("1", &trip);
    let shown = see(&mut app, "/map?w=m1");
    assert!(counts(&shown).is_empty());
    assert_eq!(
        (shown["all"].clone(), shown["here"].clone()),
        (Value::Null, json!(0))
    );
    let area = see(&mut app, "/map/pictures?area=48,16,48.4,16.8");
    assert_eq!(
        (area["total"].clone(), area["around"].clone()),
        (json!(0), Value::Null)
    );
    Ok(())
}
