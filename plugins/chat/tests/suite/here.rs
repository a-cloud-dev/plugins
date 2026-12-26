use acloud::serde_json::json;

use crate::kit::{Office, refused};

fn sees(office: &mut Office) -> String {
    let rooms = office.be("ada").props("/")["frame"]["rooms"].clone();
    let all = rooms.as_array().into_iter().flatten();
    let mut direct = all.filter(|room| room["kind"] == "direct");
    let found = direct.next().expect("a chat of two")["mates"][0]["presence"].clone();
    found.as_str().expect("a word").to_owned()
}

fn older(office: &mut Office, seen: &str, active: &str) {
    const AGED: &str = r#"UPDATE "pulse" SET "seen_at" = now() - $1::text::interval, "active_at" = now() - $2::text::interval"#;
    let (seen, active) = (seen.to_owned(), active.to_owned());
    office
        .app
        .run(|| {
            acloud::db::statement(AGED)
                .bind(seen)
                .bind(active)
                .execute()
        })
        .expect("time goes by");
}

fn beat(office: &mut Office, active: bool) {
    office
        .be("ben")
        .post("/here", json!({ "active": active, "shown": [] }));
}

fn two() -> Office {
    let mut office = Office::start();
    office.post("/talk", json!({"people": ["ben"], "key": "two"}));
    office
}

#[test]
fn who_has_the_chat_open_is_there_who_rests_is_away_and_who_left_is_gone() {
    let mut office = two();
    assert_eq!(sees(&mut office), "offline");
    beat(&mut office, true);
    assert_eq!(sees(&mut office), "available");
    older(&mut office, "1 minute", "6 minutes");
    assert_eq!(sees(&mut office), "away");
    beat(&mut office, false);
    assert_eq!(sees(&mut office), "away");
    beat(&mut office, true);
    assert_eq!(sees(&mut office), "available");
    older(&mut office, "3 minutes", "3 minutes");
    assert_eq!(sees(&mut office), "offline");
}

#[test]
fn what_somebody_chose_by_hand_stays() {
    let mut office = two();
    for chosen in ["busy", "dnd", "back", "away", "offline"] {
        beat(&mut office, true);
        office.post("/presence", json!({ "presence": chosen }));
        assert_eq!(sees(&mut office), chosen);
    }
    office
        .be("ben")
        .post("/presence", json!({"presence": "available"}));
    assert_eq!(sees(&mut office), "available");
}

fn told(office: &mut Office) -> Vec<Vec<String>> {
    let sent = &office.app.stand_ins().notifications;
    let about = sent.iter().filter(|(_, one)| one.kind == "available");
    about.map(|(people, _)| people.clone()).collect()
}

#[test]
fn whoever_asked_hears_once_that_somebody_is_available() {
    let mut office = two();
    let rooms = office.props("/")["frame"]["rooms"].clone();
    let mut all = rooms.as_array().into_iter().flatten();
    let direct = all.find(|room| room["kind"] == "direct");
    let room = direct.expect("a chat of two")["id"]
        .as_str()
        .expect("an id");
    let way = format!("/c/{room}/lookout");
    office.be("ada").post(&way, json!({ "on": true }));
    let shown = office.props(&format!("/c/{room}"));
    assert_eq!(shown["head"]["lookout"], true);

    office
        .be("ben")
        .post("/presence", json!({"presence": "busy"}));
    beat(&mut office, true);
    assert!(told(&mut office).is_empty(), "busy is not available");
    office.post("/presence", json!({"presence": "available"}));
    assert_eq!(told(&mut office), [["ada"]]);
    beat(&mut office, true);
    assert_eq!(told(&mut office).len(), 1);
    let shown = office.be("ada").props(&format!("/c/{room}"));
    assert_eq!(shown["head"]["lookout"], false);

    assert_eq!(
        refused(&office.be("cleo").post(&way, json!({ "on": true }))),
        404
    );
    let harbour = office.there("lookout");
    let answer = office.be("ada").post(&harbour, json!({ "on": true }));
    assert_eq!(refused(&answer), 422);
}
