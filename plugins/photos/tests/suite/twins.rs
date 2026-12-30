use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::testing::TestApp;

use crate::kit::{BEACH, CLIP, PLAIN, act, names, pick, props, see, started, work};

const HILLS: &[u8] = include_bytes!("../pictures/hills.jpg");
const HILLS_SMALL: &[u8] = include_bytes!("../pictures/hills-small.jpg");

fn groups(app: &mut TestApp) -> Vec<(bool, Vec<String>)> {
    let shown = see(app, "/duplicates");
    let groups = shown["groups"].as_array().cloned().unwrap_or_default();
    groups
        .iter()
        .map(|group| {
            let pictures = group["pictures"].as_array().cloned().unwrap_or_default();
            let names = pictures
                .iter()
                .map(|one| one["name"].as_str().unwrap_or_default().to_owned());
            (group["exact"] == true, names.collect())
        })
        .collect()
}

fn ids(app: &mut TestApp) -> Vec<Value> {
    let shown = see(app, "/duplicates");
    let pictures = shown["groups"][0]["pictures"].as_array().cloned();
    pictures
        .unwrap_or_default()
        .iter()
        .map(|one| one["id"].clone())
        .collect()
}

fn filled(app: &mut TestApp) -> acloud::Result<String> {
    let trip = app.stand_ins().add_folder(None, "Trip");
    for (name, content) in [
        ("small.jpg", HILLS_SMALL),
        ("hills.jpg", HILLS),
        ("beach.jpg", BEACH),
        ("plain.png", PLAIN),
        ("plain copy.png", PLAIN),
        ("clip.mp4", CLIP),
        ("clip copy.mp4", CLIP),
    ] {
        app.stand_ins().add_file(Some(&trip), name, content);
    }
    pick(app, &trip)?;
    Ok(trip)
}

fn sorted(mut groups: Vec<(bool, Vec<String>)>) -> Vec<(bool, Vec<String>)> {
    groups.sort();
    groups
}

fn group(exact: bool, names: [&str; 2]) -> (bool, Vec<String>) {
    (exact, names.map(str::to_owned).to_vec())
}

#[test]
fn the_same_file_and_a_smaller_copy_stand_together_the_best_first() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;

    assert_eq!(
        sorted(groups(&mut app)),
        [
            group(false, ["hills.jpg", "small.jpg"]),
            group(true, ["clip.mp4", "clip copy.mp4"]),
            group(true, ["plain.png", "plain copy.png"]),
        ]
    );
    assert_eq!(see(&mut app, "/duplicates")["waiting"], 0);
    Ok(())
}

#[test]
fn tidying_up_puts_only_exact_copies_away_and_can_be_undone() -> acloud::Result<()> {
    let mut app = started()?;
    filled(&mut app)?;

    let tidied = props(app.visit(Method::Post, "/duplicates/tidy", &json!({})));
    assert_eq!(tidied["ids"].as_array().map(Vec::len), Some(2));
    assert_eq!(groups(&mut app), [group(false, ["hills.jpg", "small.jpg"])]);
    let mut kept = names(&see(&mut app, "/"));
    kept.sort();
    assert_eq!(
        kept,
        [
            "beach.jpg",
            "clip.mp4",
            "hills.jpg",
            "plain.png",
            "small.jpg"
        ]
    );

    act(
        &mut app,
        "/hide",
        &json!({ "ids": tidied["ids"], "on": false }),
    );
    assert_eq!(groups(&mut app).len(), 3);
    Ok(())
}

#[test]
fn who_keeps_all_is_not_asked_again_until_another_copy_comes() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "a.png", PLAIN);
    app.stand_ins().add_file(Some(&trip), "b.png", PLAIN);
    pick(&mut app, &trip)?;
    app.deliver_file_events()?;
    let both = ids(&mut app);
    act(
        &mut app,
        "/duplicates/part",
        &json!({ "ids": both, "on": true }),
    );
    assert!(groups(&mut app).is_empty());

    app.stand_ins().add_file(Some(&trip), "c.png", PLAIN);
    app.deliver_file_events()?;
    work(&mut app)?;
    assert_eq!(groups(&mut app).len(), 1);

    act(
        &mut app,
        "/duplicates/part",
        &json!({ "ids": both, "on": false }),
    );
    assert_eq!(groups(&mut app)[0].1.len(), 3);
    Ok(())
}

#[test]
fn nobody_hears_of_the_same_picture_at_somebody_else() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = filled(&mut app)?;
    let own = ids(&mut app);

    app.sign_in("2", "Ben");
    let other = app.stand_ins().add_folder(None, "Ben");
    app.stand_ins().set_owner(&other, "2");
    app.stand_ins().add_file(Some(&other), "mine.jpg", HILLS);
    app.stand_ins().give_file("2", &other, false);
    act(&mut app, "/folders", &json!({ "folder": other }));
    work(&mut app)?;
    let shown = see(&mut app, "/duplicates");
    assert_eq!((&shown["total"], &shown["copies"]), (&json!(0), &json!(0)));
    let parted = json!({ "ids": own, "on": true });
    let refused = app.visit(Method::Post, "/duplicates/part", &parted);
    let unknown = app.visit(
        Method::Post,
        "/duplicates/part",
        &json!({ "ids": [98765, 98766], "on": true }),
    );
    assert!(matches!(refused, Answer::NotFound), "{refused:?}");
    assert_eq!(refused, unknown);
    let tidied = props(app.visit(Method::Post, "/duplicates/tidy", &json!({})));
    assert_eq!(tidied["ids"], json!([]));

    app.sign_in("1", "Ada");
    assert_eq!(groups(&mut app).len(), 3);
    app.stand_ins().take_back_file("1", &trip);
    let shown = see(&mut app, "/duplicates");
    assert_eq!((&shown["total"], &shown["copies"]), (&json!(0), &json!(0)));
    Ok(())
}

#[test]
fn a_changed_file_is_no_longer_the_same() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    app.stand_ins().add_file(Some(&trip), "a.jpg", HILLS);
    let other = app.stand_ins().add_file(Some(&trip), "b.jpg", HILLS);
    pick(&mut app, &trip)?;
    assert_eq!(groups(&mut app), [group(true, ["a.jpg", "b.jpg"])]);
    app.deliver_file_events()?;

    app.stand_ins().write_file(&other, BEACH);
    app.deliver_file_events()?;
    work(&mut app)?;
    assert!(groups(&mut app).is_empty());
    Ok(())
}

#[test]
fn a_long_video_is_the_same_only_when_every_part_is() -> acloud::Result<()> {
    let mut app = started()?;
    let trip = app.stand_ins().add_folder(None, "Trip");
    let rest = vec![7_u8; 5 * 1024 * 1024];
    let length = u32::try_from(rest.len() + 8).unwrap_or_default();
    let long = [CLIP, &length.to_be_bytes(), b"free", &rest].concat();
    let mut other = long.clone();
    if let Some(last) = other.last_mut() {
        *last = 8;
    }
    app.stand_ins().add_file(Some(&trip), "a.mp4", &long);
    app.stand_ins().add_file(Some(&trip), "b.mp4", &other);
    pick(&mut app, &trip)?;
    assert!(groups(&mut app).is_empty());

    app.deliver_file_events()?;
    app.stand_ins().add_file(Some(&trip), "c.mp4", &long);
    app.deliver_file_events()?;
    work(&mut app)?;
    assert_eq!(groups(&mut app), [group(true, ["a.mp4", "c.mp4"])]);
    Ok(())
}
