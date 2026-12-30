use acloud::serde_json::json;

use crate::kit::{COMPANY, Kit, holder};

#[test]
fn people_are_found_by_name_title_and_department() {
    let mut kit = Kit::start();
    kit.import("company.csv", COMPANY);
    let batch = kit.app.search_entries(None, 200).expect("entries");
    assert_eq!((batch.entries.len(), batch.next), (60, None));
    let omar = batch.entries.iter().find(|one| one.title == "Omar Haddad");
    let omar = omar.expect("an entry").clone();
    assert_eq!(omar.text, "Lead Early Shift · Production · Lübeck");
    let seat = kit.named("Omar Haddad").id;
    assert_eq!(omar.path, format!("/c/{}?at={seat}", kit.chart));
    assert_eq!(omar.about[0].id, kit.chart.to_string());
}

#[test]
fn all_entries_come_in_parts() {
    let mut kit = Kit::start();
    kit.import("company.csv", COMPANY);
    let mut after = None;
    let mut count = 0;
    loop {
        let batch = kit.app.search_entries(after, 25).expect("entries");
        count += batch.entries.len();
        after = batch.next;
        if after.is_none() {
            break;
        }
    }
    assert_eq!(count, 60);
}

#[test]
fn the_picker_says_who_has_a_position_already() {
    let mut kit = Kit::start();
    let seat = kit.account("2", "Mechanic", None);
    let path = kit.at("/people?q=e");
    let found = crate::kit::value(kit.get(&path));
    let of = |id: &str| {
        let all = found.as_array().into_iter().flatten();
        all.clone().find(|one| one["id"] == id).cloned()
    };
    assert_eq!(of("2").map(|one| one["seat"].clone()), Some(json!(seat)));
    assert_eq!(of("3").map(|one| one["seat"].clone()), Some(json!(null)));
    assert_eq!(kit.ben().get(&path), acloud::pages::Answer::Denied);
}

#[test]
fn a_card_names_everybody_around_a_person() {
    let mut kit = Kit::start();
    let top = kit.person("Mara Lindqvist", "Director", None);
    let other = kit.person("Elif Yildirim", "Sales", Some(top));
    let seat = kit.add(json!({"title": "Production", "lead": top, "second": other, "deputy": other, "holders": [holder("Jonas Barkholt")]}));
    let card = kit.card(seat);
    assert_eq!(card["lead"]["label"], "Mara Lindqvist");
    assert_eq!(card["second"]["label"], "Elif Yildirim");
    assert_eq!(card["deputy"]["seat"], other);
    assert_eq!(kit.card(other)["stands_in"][0]["label"], "Jonas Barkholt");
}
