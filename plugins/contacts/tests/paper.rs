use crate::kit::Kit;
use acloud::serde_json::json;

fn names(portion: &acloud::serde_json::Value) -> Vec<String> {
    let people = portion["people"].as_array().expect("people");
    let names = people.iter().filter_map(|one| one["name"].as_str());
    names.map(ToOwned::to_owned).collect()
}

#[test]
fn what_is_printed_is_what_the_list_shows_in_its_order() {
    let mut kit = Kit::start();
    for (given, family, label) in [
        ("Tom", "Berg", "Choir"),
        ("Ida", "Lund", "Choir"),
        ("Ada", "Zander", "Work"),
    ] {
        kit.create(json!({"given": given, "family": family, "labels": [label],
            "notes": "n".repeat(3_000), "phones": [{"label": "home", "value": "+49 30 555 0101"}]}));
    }
    let all = kit.data("/print/cards");
    assert_eq!(names(&all), ["Ada Zander", "Ida Lund", "Tom Berg"]);
    assert_eq!((&all["total"], &all["pages"]), (&json!(3), &json!(1)));
    assert_eq!(all["people"][0]["phones"][0]["value"], "+49 30 555 0101");
    assert_eq!(
        all["people"][0]["notes"]
            .as_str()
            .map(|n| n.chars().count()),
        Some(1_001)
    );
    kit.put("/prefs", json!({"sort": "last", "columns": ["email"]}));
    let choir = kit.data("/print/cards?label=Choir");
    assert_eq!(names(&choir), ["Tom Berg", "Ida Lund"]);
    assert_eq!(names(&kit.data("/print/cards?q=zander")), ["Ada Zander"]);
}

#[test]
fn chosen_people_are_printed_in_the_order_given_and_foreign_ones_never() {
    let mut kit = Kit::start();
    let tom = kit.create(json!({"given": "Tom"}));
    let ida = kit.create(json!({"given": "Ida"}));
    let path = format!("/print/cards?ids={tom},{ida}");
    assert_eq!(names(&kit.data(&path)), ["Tom", "Ida"]);
    assert_eq!(
        kit.props(&format!("/print?ids={tom},{ida}"))["ids"],
        json!([tom, ida])
    );
    assert!(names(&kit.ben().data(&path)).is_empty());
}
