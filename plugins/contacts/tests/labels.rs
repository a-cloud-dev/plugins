mod kit;

use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use kit::{Kit, is_refused};

fn labels(kit: &mut Kit) -> Value {
    kit.props("/")["frame"]["labels"].clone()
}

#[test]
fn labels_are_made_given_renamed_and_deleted() {
    let mut kit = Kit::start();
    let ida = kit.create(json!({"name": "Ida Lund", "labels": ["Choir"]}));
    let ben = kit.create(json!({"name": "Ben Cole"}));
    kit.post("/labels", json!({"name": "Crew"}));
    assert_eq!(
        labels(&mut kit),
        json!([{"name": "Choir", "count": 1}, {"name": "Crew", "count": 0}])
    );
    let put = json!({"ids": [ida, ben], "add": ["Crew"], "remove": ["Choir"]});
    assert_eq!(kit.put("/labels/apply", put), Answer::Done);
    assert_eq!(labels(&mut kit), json!([{"name": "Crew", "count": 2}]));
    kit.put("/labels", json!({"from": "Crew", "name": "Night crew"}));
    assert_eq!(kit.names("/?label=Night+crew"), ["Ben Cole", "Ida Lund"]);
    kit.delete("/labels", json!({"name": "Night crew"}));
    assert_eq!(labels(&mut kit), json!([]));
    assert_eq!(kit.names("/").len(), 2);
}

#[test]
fn a_label_can_take_its_contacts_with_it() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Ida Lund", "labels": ["Choir"]}));
    kit.create(json!({"name": "Ben Cole"}));
    kit.delete("/labels", json!({"name": "Choir", "contacts": true}));
    assert_eq!(kit.names("/"), ["Ben Cole"]);
    assert_eq!(kit.props("/bin")["events"]["total"], 1);
}

#[test]
fn the_word_of_the_star_is_not_a_label() {
    let mut kit = Kit::start();
    assert!(is_refused(&kit.post("/labels", json!({"name": "Starred"}))));
    assert!(is_refused(&kit.post("/labels", json!({"name": " "}))));
}

#[test]
fn own_empty_labels_stay_with_their_person() {
    let mut kit = Kit::start();
    kit.post("/labels", json!({"name": "Secret"}));
    kit.ben();
    assert_eq!(labels(&mut kit), json!([]));
}
