use acloud::serde_json::json;

use crate::kit::Kit;

fn known() -> Kit {
    let mut kit = Kit::start();
    let mut held = kit.app.stand_ins();
    held.confirm_address("2", "ben@example.org");
    held.set_time_zone("2", "Europe/Lisbon");
    drop(held);
    kit
}

#[test]
fn the_directory_shows_people_and_no_groups() {
    let mut kit = known();
    let all = kit.props("/directory");
    let names: Vec<&str> = all["people"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Ada Berg", "Ben Cole", "Cleo Diaz"]);
    let found = kit.props("/directory?q=cole");
    assert_eq!(
        found["people"],
        json!([{"id": "2", "name": "Ben Cole", "account": "ben"}])
    );
}

#[test]
fn a_colleague_and_the_saved_contact_lead_to_each_other() {
    let mut kit = known();
    let ben =
        json!({"name": "Ben Cole", "emails": [{"label": "work", "value": "ben@example.org"}]});
    let id = kit.create(ben);
    kit.create(
        json!({"name": "Ben Cole", "emails": [{"label": "home", "value": "other@example.org"}]}),
    );
    let card = kit.props("/directory/2")["card"].clone();
    assert_eq!(card["saved"], json!([{"id": id, "name": "Ben Cole"}]));
    let page = kit.props(&format!("/c/{id}"));
    assert_eq!(page["colleague"]["id"], "2");
}

#[test]
fn a_search_finds_colleagues_beside_contacts_and_copies_nobody() {
    let mut kit = known();
    let page = kit.props("/?q=ben");
    assert_eq!(page["colleagues"][0]["name"], "Ben Cole");
    assert_eq!(page["found"]["total"], 0);
    assert_eq!(kit.props("/")["colleagues"], json!([]));
}

#[test]
fn a_person_who_is_gone_has_no_card() {
    let mut kit = known();
    assert!(kit.props("/directory/99")["card"].is_null());
}
