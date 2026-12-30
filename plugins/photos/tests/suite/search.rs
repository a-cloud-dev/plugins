use acloud::db::statement;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::kit::{BEACH, PLAIN, act, id_of, names, pick, props, see, started};

fn found(app: &mut TestApp, words: &str) -> Vec<String> {
    let mut found = names(&searched(app, words));
    found.sort();
    found
}

fn searched(app: &mut TestApp, words: &str) -> Value {
    let words: String = words.bytes().map(|byte| format!("%{byte:02X}")).collect();
    props(crate::kit::opened(app, &format!("/search?q={words}")))
}

fn hints(app: &mut TestApp, words: &str) -> Vec<(String, String, i64)> {
    let asked = json!({ "words": words, "german": true });
    let hints = props(app.visit(Method::Post, "/hints", &asked));
    let text = |hint: &Value, key: &str| hint[key].as_str().unwrap_or_default().to_owned();
    let all = hints.as_array().cloned().unwrap_or_default();
    all.iter()
        .map(|hint| {
            let count = hint["count"].as_i64().unwrap_or_default();
            (text(hint, "kind"), text(hint, "label"), count)
        })
        .collect()
}

fn filled(app: &mut TestApp) -> acloud::Result<String> {
    let trip = app.stand_ins().add_folder(None, "Urlaub");
    app.stand_ins().add_file(Some(&trip), "beach.jpg", BEACH);
    app.stand_ins().add_file(Some(&trip), "Straße.png", PLAIN);
    pick(app, &trip)?;
    app.run(|| {
        statement(
            r#"UPDATE "photo" SET "place" = 'Munich, Bavaria, Germany',
                   "place_de" = 'München, Bayern, Deutschland', "camera" = 'Canon EOS 5D',
                   "taken" = 1754697600,
                   "words" = 'canon eos 5d munich, bavaria, germany munchen, bayern, deutschland'
               WHERE "name" = 'beach.jpg'"#,
        )
        .execute()
    })?;
    Ok(trip)
}

#[test]
fn pictures_are_found_by_place_camera_day_name_and_folder_together() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;

    for words in [
        "München",
        "munich",
        "Canon Bayern",
        "August 2025",
        "Fotos in München im Sommer 2025",
        "9.8.2025 beach",
        "BEACH",
    ] {
        assert_eq!(found(&mut app, words), ["beach.jpg"], "{words}");
    }
    assert_eq!(found(&mut app, "strasse"), ["Straße.png"]);
    assert_eq!(found(&mut app, "urlaub"), ["Straße.png", "beach.jpg"]);
    for words in [
        "München 2024",
        "Videos München",
        "Nikon",
        "Canon Strasse",
        "%",
        "_",
    ] {
        assert!(found(&mut app, words).is_empty(), "{words}");
    }
    Ok(())
}

#[test]
fn a_search_shows_the_archive_too_and_keeps_its_words_while_scrolling() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");
    act(&mut app, "/hide", &json!({ "ids": [beach], "on": true }));

    let shown = searched(&mut app, "München");
    assert_eq!(names(&shown), ["beach.jpg"]);
    assert_eq!(shown["query"], "München");
    let sight = json!({ "start": 0, "most": 60, "lens": "search", "query": "München & 100 %", "whole": [], "w": "a1" });
    let back = app.visit(Method::Post, "/sight", &sight);
    assert_eq!(
        back,
        Answer::Redirect("/search?q=M%C3%BCnchen%20%26%20100%20%25&w=a1".to_owned())
    );
    let range = json!({ "lens": "search", "query": "München", "from": 0, "to": 9 });
    let chosen = app.visit(Method::Post, "/range", &range);
    assert_eq!(chosen, Answer::Data(format!("[{beach}]")));
    Ok(())
}

#[test]
fn hints_name_places_cameras_and_folders_with_their_pictures() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;

    let hint = |kind: &str, label: &str, count| (kind.to_owned(), label.to_owned(), count);
    assert_eq!(hints(&mut app, "mün"), [hint("place", "München", 1)]);
    assert_eq!(hints(&mut app, "can"), [hint("camera", "Canon EOS 5D", 1)]);
    assert_eq!(hints(&mut app, "url"), [hint("folder", "Urlaub", 0)]);
    assert!(hints(&mut app, "").is_empty());
    Ok(())
}

#[test]
fn people_are_found_by_name_and_only_by_who_named_them() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");
    let person = crate::people::seen(&mut app, "1", "Anna May", &[beach], 3);
    crate::people::seen(&mut app, "2", "Anna Fremd", &[], 4);

    assert_eq!(found(&mut app, "anna"), ["beach.jpg"]);
    assert_eq!(found(&mut app, "May August 2025"), ["beach.jpg"]);
    assert!(found(&mut app, "Fremd").is_empty());
    let hint = ("person".to_owned(), "Anna May".to_owned(), 0);
    assert_eq!(hints(&mut app, "ann"), [hint]);
    assert!(person > 0);
    Ok(())
}

#[test]
fn nobody_finds_anything_of_somebody_else() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = filled(&mut app)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");
    crate::people::seen(&mut app, "1", "Anna", &[beach], 3);

    app.sign_in("2", "Ben");
    for words in ["München", "beach", "Canon", "Anna", "Urlaub", "2025"] {
        let shown = searched(&mut app, words);
        assert_eq!(shown["total"], 0, "{words}");
        assert_eq!(shown["days"], json!([]), "{words}");
        assert!(hints(&mut app, words).is_empty(), "{words}");
    }

    app.stand_ins().take_back_file("1", &trip);
    app.sign_in("1", "Ada");
    for words in ["München", "beach", "Canon", "Anna", "Urlaub"] {
        assert_eq!(searched(&mut app, words)["total"], 0, "{words}");
    }
    for words in ["München", "Canon", "Urlaub"] {
        assert!(hints(&mut app, words).is_empty(), "{words}");
    }
    Ok(())
}

fn seen_in_the_cloud(app: &mut TestApp, words: &str) -> acloud::Result<Vec<(String, String)>> {
    let hits = app.run(|| acloud::search::find(words, None, 10))?;
    Ok(hits.into_iter().map(|hit| (hit.title, hit.path)).collect())
}

#[test]
fn the_search_of_the_cloud_finds_an_album_only_for_who_has_it() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;
    let beach = id_of(&see(&mut app, "/"), "beach.jpg");
    act(
        &mut app,
        "/albums",
        &json!({ "name": "Hochzeit", "ids": [beach] }),
    );
    let made =
        app.run(|| statement(r#"SELECT max("id") FROM "album""#).one::<(acloud::prelude::Id,)>())?;
    let album = made.map(|(id,)| id.get()).unwrap_or_default();
    let hit = ("Hochzeit".to_owned(), format!("/albums/{album}"));
    assert_eq!(seen_in_the_cloud(&mut app, "hochzeit")?, vec![hit.clone()]);

    app.sign_in("2", "Ben");
    assert!(seen_in_the_cloud(&mut app, "hochzeit")?.is_empty());
    assert!(hints(&mut app, "hoch").is_empty());
    app.sign_in("1", "Ada");
    crate::albums::share(&mut app, album, "2", "view");
    app.sign_in("2", "Ben");
    assert_eq!(seen_in_the_cloud(&mut app, "hochzeit")?, [hit]);

    app.sign_in("1", "Ada");
    let entries = app.search_entries(None, 100)?.entries;
    assert_eq!(entries.len(), 1);
    assert!(entries[0].text.is_empty());
    app.visit(
        Method::Put,
        &format!("/albums/{album}"),
        &json!({ "name": "Taufe" }),
    );
    assert!(seen_in_the_cloud(&mut app, "hochzeit")?.is_empty());
    assert_eq!(seen_in_the_cloud(&mut app, "taufe")?.len(), 1);
    app.visit(Method::Delete, &format!("/albums/{album}"), &json!({}));
    assert!(seen_in_the_cloud(&mut app, "taufe")?.is_empty());
    Ok(())
}
