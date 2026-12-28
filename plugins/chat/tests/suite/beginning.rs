use acloud::serde_json::{Value, json};

use crate::kit::{Office, go, texts};

fn begun(office: &mut Office, people: &[&str], name: &str) -> String {
    let wanted = json!({"people": people, "name": name, "key": office.key()});
    let way = go(office.post("/talk", wanted));
    way.trim_start_matches("/c/").to_owned()
}

fn met(office: &mut Office, people: &str) -> Value {
    office.props(&format!("/people?with={people}"))["met"].clone()
}

#[test]
fn a_new_message_shows_the_chat_these_people_have() {
    let mut office = Office::start();
    let pair = begun(&mut office, &["ben"], "");
    let group = begun(&mut office, &["ben", "cleo"], "Night");
    office.heard_in(&pair, "ada", "Only for Ben");
    office.heard_in(&group, "ada", "For both");

    let shown = met(&mut office, "ben");
    assert_eq!(shown["room"]["id"], pair);
    assert!(texts(&shown["messages"]).contains(&"Only for Ben"));
    let shown = met(&mut office, "cleo,ben,ada,ben");
    assert_eq!(shown["room"]["id"], group);
    assert!(texts(&shown["messages"]).contains(&"For both"));
}

#[test]
fn the_newest_of_two_groups_with_the_same_people_is_shown() {
    let mut office = Office::start();
    let first = begun(&mut office, &["ben", "cleo"], "First");
    let second = begun(&mut office, &["ben", "cleo"], "Second");
    office.heard_in(&second, "ada", "one");
    office.heard_in(&first, "ada", "two");
    assert_eq!(met(&mut office, "ben,cleo")["room"]["id"], first);
}

#[test]
fn one_more_or_one_less_is_another_chat_and_a_channel_is_none() {
    let mut office = Office::start();
    begun(&mut office, &["ben", "cleo"], "Night");
    office.room("pier", &["ada", "dario"]);
    for people in ["", "ben", "ben,cleo,dario", "dario", "nobody"] {
        assert_eq!(met(&mut office, people), Value::Null, "{people}");
    }
}

#[test]
fn a_chat_of_others_is_never_shown() {
    let mut office = Office::start();
    let group = begun(&mut office, &["ben", "cleo"], "Night");
    office.heard_in(&group, "ada", "Between us three");
    office.be("dario");
    for people in ["ada,ben,cleo", "ben,cleo", "ada"] {
        assert_eq!(met(&mut office, people), Value::Null, "{people}");
    }
}

#[test]
fn a_link_names_the_people_it_is_for() {
    let mut office = Office::start();
    let to = office.props("/people?with=ben,ghost,ada")["to"].clone();
    let names: Vec<&str> = to
        .as_array()
        .expect("people")
        .iter()
        .filter_map(|person| person["name"].as_str())
        .collect();
    assert_eq!(names, ["ben", "ada"]);
}
