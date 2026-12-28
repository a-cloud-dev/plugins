use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Office, go, refused, value};

fn team(office: &mut Office) -> (String, String) {
    let people = json!([{"id": "ben", "name": "ben"}, {"id": "cleo", "name": "cleo"}]);
    let wanted = json!({"name": "Harbour", "about": "", "general": "General", "people": people, "key": "team"});
    let path = go(office.post("/teams", wanted));
    let id = office.props("/teams")["frame"]["teams"][0]["id"].to_string();
    for person in ["ben", "cleo"] {
        office.be(person).props(&path);
    }
    office.be("ada");
    (path, format!("/teams/{id}"))
}

fn news(office: &mut Office, person: &str) -> Value {
    office.be(person).props("/activity")["frame"]["news"].clone()
}

#[test]
fn a_tag_calls_its_people_and_nobody_else() {
    let mut office = Office::start();
    let (path, at) = team(&mut office);
    let tags = format!("{at}/tags");
    let wanted = json!({"name": "Night shift", "people": ["ben", "stranger"]});
    assert_eq!(refused(&office.be("ben").post(&tags, wanted.clone())), 403);
    assert_eq!(office.be("ada").post(&tags, wanted), Answer::Done);
    let shown = office.props(&at)["tags"][0].clone();
    assert_eq!(shown["people"], json!(["ben"]));
    let words = json!({"text": "@Night shift, the pier is shut", "key": "a"});
    value(office.post(&format!("{path}/say"), words));
    assert_eq!(news(&mut office, "ben"), 1);
    assert_eq!(news(&mut office, "cleo"), 0);
    let head = office.be("ben").props(&path)["head"]["tags"].clone();
    assert_eq!(head, json!([{"name": "Night shift", "mine": true}]));
}

#[test]
fn a_tag_has_a_name_of_its_own_and_loses_who_leaves_the_team() {
    let mut office = Office::start();
    let (_, at) = team(&mut office);
    let tags = format!("{at}/tags");
    let both = json!({"name": "Crew", "people": ["ben", "cleo"]});
    assert_eq!(office.post(&tags, both), Answer::Done);
    for name in ["crew", "Team", "a@b", " "] {
        let wanted = json!({"name": name, "people": ["ben"]});
        assert_eq!(refused(&office.post(&tags, wanted)), 422, "{name}");
    }
    let nobody = json!({"name": "Empty", "people": []});
    assert_eq!(refused(&office.post(&tags, nobody)), 422);
    office.post(&format!("{at}/remove"), json!({"person": "ben"}));
    let left = office.props(&at)["tags"][0].clone();
    assert_eq!(left["people"], json!(["cleo"]));
    let one = format!("{tags}/{}", left["id"]);
    let renamed = json!({"name": "crew", "people": ["ada"]});
    assert_eq!(office.post(&one, renamed), Answer::Done);
    assert_eq!(office.props(&at)["tags"][0]["people"], json!(["ada"]));
    assert_eq!(refused(&office.be("cleo").delete(&one)), 403);
    assert_eq!(office.be("ada").delete(&one), Answer::Done);
    assert_eq!(office.props(&at)["tags"], json!([]));
}

#[test]
fn a_tag_that_begins_like_a_word_for_all_calls_only_its_people() {
    let mut office = Office::start();
    let (path, at) = team(&mut office);
    let wanted = json!({"name": "team lead", "people": ["ben"]});
    assert_eq!(office.post(&format!("{at}/tags"), wanted), Answer::Done);
    let words = json!({"text": "@team lead, the pier is shut", "key": "a"});
    value(office.post(&format!("{path}/say"), words));
    assert_eq!(news(&mut office, "ben"), 1);
    assert_eq!(news(&mut office, "cleo"), 0);
}
