use acloud::pages::Answer;
use acloud::serde_json::json;

use crate::kit::{Kit, reason};

#[test]
fn a_chart_is_deleted_only_with_its_name() {
    let mut kit = Kit::start();
    kit.person("Mara Lindqvist", "Director", None);
    let path = kit.at("");
    let why = reason(kit.delete(&path, json!({"name": "Harbour"})));
    assert!(why.contains("Type the name"));
    let gone = kit.delete(&path, json!({"name": "Harbour works"}));
    assert_eq!(gone, Answer::Redirect("/".to_owned()));
    assert_eq!(kit.get(&path), Answer::NotFound);
}

#[test]
fn a_new_chart_is_seen_by_nobody_else() {
    let mut kit = Kit::private();
    kit.person("Mara Lindqvist", "Director", None);
    let path = kit.at("");
    assert_eq!(kit.ben().get(&path), Answer::NotFound);
    assert_eq!(kit.guest().get(&path), Answer::NotFound);
}

#[test]
fn a_guest_sees_a_chart_only_when_it_is_shared_with_them() {
    let mut kit = Kit::start();
    let seat = kit.person("Mara Lindqvist", "Director", None);
    let entry = format!("seat-{seat}");
    let paths = ["", "/changes", "/export", "/columns?from=0"].map(|path| kit.at(path));
    for path in &paths {
        assert_eq!(kit.guest().get(path), Answer::NotFound, "{path}");
    }
    let told = kit.app.tool("who_leads", &json!({"person": "Mara"}));
    assert!(told.expect("an answer").text.contains("Nobody"));
    assert!(!kit.app.stand_ins().finds("4", &entry));
    assert!(kit.app.stand_ins().finds("2", &entry));
    kit.ada().let_in("user:4", Some("view"));
    assert_eq!(kit.guest().named("Mara Lindqvist").id, seat);
}

#[test]
fn everyone_is_not_offered_while_guests_cannot_be_left_out() {
    let mut kit = Kit::private();
    let path = kit.at("/access");
    let input = json!({"id": "everyone", "role": "view"});
    assert!(reason(kit.put(&path, input)).contains("guests"));
    let asked = kit.at("/access?q=every");
    assert_eq!(crate::kit::value(kit.get(&asked)), json!([]));
    let input = json!({"id": "user:1", "role": "view"});
    assert_eq!(reason(kit.put(&path, input)), "The owner always has access");
}

#[test]
fn a_manager_shares_and_people_are_found_for_it() {
    let mut kit = Kit::start();
    kit.let_in("user:2", Some("manage"));
    let path = kit.at("/access?q=cleo");
    let found = crate::kit::value(kit.ben().get(&path));
    assert_eq!(found[0]["id"], "user:3");
    kit.let_in("user:3", Some("edit"));
    let path = kit.at("/settings");
    let entries = kit.props(&path)["access"]["entries"].clone();
    let roles: Vec<_> = entries
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| (one["id"].clone(), one["role"].clone()))
        .collect();
    assert!(roles.contains(&(json!("group:10"), json!("view"))));
    assert!(roles.contains(&(json!("user:3"), json!("edit"))));
}

#[test]
fn only_known_fields_are_hidden() {
    let mut kit = Kit::start();
    kit.settle(false, true, &["phone", "name", "salary"]);
    let path = kit.at("/settings");
    assert_eq!(kit.props(&path)["hidden"], json!(["phone"]));
}

#[test]
fn several_charts_stand_side_by_side() {
    let mut kit = Kit::start();
    kit.post("/charts", json!({"name": "Alster branch"}));
    let first = kit.get("/");
    assert_ne!(first, Answer::Redirect(kit.at("")));
    let path = kit.at("");
    let charts = kit.props(&path)["frame"]["charts"].clone();
    assert_eq!(charts[0]["name"], "Alster branch");
    assert_eq!(charts[1]["name"], "Harbour works");
}

#[test]
fn a_part_of_the_chart_hides_what_the_chart_hides() {
    let mut kit = Kit::start();
    let lead = kit.person("Mara Lindqvist", "Director", None);
    let mut jonas = crate::kit::holder("Jonas Barkholt");
    jonas["place"] = json!("Kiel");
    kit.add(json!({"title": "Head", "lead": lead, "holders": [jonas]}));
    kit.settle(false, true, &["place"]);
    let path = kit.at("/columns?from=1");
    let mine = crate::kit::value(kit.get(&path)).to_string();
    let theirs = crate::kit::value(kit.ben().get(&path)).to_string();
    assert!(mine.contains("Kiel") && !mine.contains("Mara"), "{mine}");
    assert!(
        theirs.contains("Jonas") && !theirs.contains("Kiel"),
        "{theirs}"
    );
}
