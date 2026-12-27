use acloud::serde_json::{Value, json};

use crate::kit::{Office, go, refused, room_named, texts};

#[test]
fn who_is_added_is_in_at_once_and_misses_no_call_for_everybody() {
    let mut office = Office::start();
    let key = office.key();
    let wanted = json!({"name": "Pilots", "about": "", "general": "general",
        "people": [{"id": "ben", "name": "ben"}], "key": key});
    let path = go(office.post("/teams", wanted));
    let room = path.trim_start_matches("/c/").to_owned();
    office.heard_in(&room, "ada", "Boats out at six @team");

    let shown = office.be("ben").props("/activity");
    assert!(shown.to_string().contains("Boats out at six"), "{shown}");
}

#[test]
fn a_group_has_a_name_from_the_start_or_later_and_nobody_has_to_accept() {
    let mut office = Office::start();
    let key = office.key();
    let wanted = json!({"people": ["ben", "cleo"], "name": "Tide watch", "key": key});
    let path = go(office.post("/talk", wanted));

    let shown = office.be("ben").props(&path);
    assert_eq!(shown["room"]["name"], "Tide watch");
    assert_eq!(shown["room"]["invited"], false);
    let said = json!({"text": "On my way", "key": "k"});
    office.post(&format!("{path}/say"), said);
    let settings = format!("{path}/settings");
    let refusal = office.post(&settings, json!({"name": "Mine"}));
    assert_eq!(refused(&refusal), 403);

    office
        .be("ada")
        .post(&settings, json!({"name": "Night watch"}));
    let shown = office.be("cleo").props(&path);
    assert_eq!(shown["room"]["name"], "Night watch");
    assert_eq!(texts(&shown["messages"]), ["On my way"]);
}

#[test]
fn a_name_for_two_people_is_left_out() {
    let mut office = Office::start();
    let key = office.key();
    let wanted = json!({"people": ["ben"], "name": "Us", "key": key});
    let path = go(office.post("/talk", wanted));
    let props = office.props(&path);
    assert_eq!(room_named(&props, "Us"), Value::Null);
}
