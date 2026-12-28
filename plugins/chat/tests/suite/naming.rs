use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

use crate::kit::{Office, go, told, value};

const PEOPLE: [(&str, &str); 3] = [
    ("1", "Ada"),
    ("2", "Ada O'Berg"),
    ("3", "Ada O'Berg (Harbour)"),
];

fn office() -> (Office, String) {
    let mut office = Office::start();
    for (id, name) in PEOPLE {
        office.app.stand_ins().add_person(id, name);
    }
    let everyone = PEOPLE.map(|(id, _)| id);
    let wanted =
        json!({"name": "Pier", "topic": "", "people": everyone, "listed": false, "key": "pier"});
    let path = go(office.post("/channels", wanted));
    for (id, name) in PEOPLE {
        office.app.sign_in(id, name);
        let joined = office
            .app
            .visit(Method::Post, &format!("{path}/join"), &json!({}));
        assert_eq!(joined, Answer::Done);
    }
    office.be("ada");
    told(&mut office);
    (office, path)
}

fn called(office: &mut Office, path: &str, text: &str) -> Vec<String> {
    let words = json!({"text": text, "key": office.key()});
    value(office.post(&format!("{path}/say"), words));
    let mut people: Vec<String> = told(office)
        .into_iter()
        .filter(|(_, kind)| kind == "mention")
        .flat_map(|(people, _)| people)
        .collect();
    people.sort();
    people
}

#[test]
fn a_mention_calls_the_one_with_the_whole_name_and_nobody_with_a_part_of_it() {
    let (mut office, path) = office();
    let mut calls = |text: &str| called(&mut office, &path, text);
    assert_eq!(calls("@Ada O'Berg (Harbour) can you look?"), ["3"]);
    assert_eq!(calls("Ask *@Ada O'Berg (Harbour)*, please"), ["3"]);
    assert_eq!(calls("@Ada O'Berg, can you look?"), ["2"]);
    assert_eq!(calls("@Ada: look"), ["1"]);
    assert_eq!(calls("@Ada and @Ada O'Berg"), ["1", "2"]);
    assert_eq!(calls("mail@Ada and @Adam"), Vec::<String>::new());
}

#[test]
fn a_mention_of_a_long_name_is_shown_to_that_person_alone() {
    let (mut office, path) = office();
    called(&mut office, &path, "@Ada O'Berg (Harbour) can you look?");
    let mentions = PEOPLE.map(|(id, name)| {
        office.app.sign_in(id, name);
        office.props(&path)["room"]["mentions"].clone()
    });
    assert_eq!(mentions, [json!(0), json!(0), json!(1)]);
    let found: Value = office.props("/activity")["notices"].clone();
    assert_eq!(found[0]["words"], "@Ada O'Berg (Harbour) can you look?");
}
