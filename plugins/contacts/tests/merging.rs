use crate::kit::{Kit, card, is_refused};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

#[test]
fn duplicates_are_suggested_and_merged_without_loss() {
    let mut kit = Kit::start();
    kit.phone_adds(
        "a",
        &card(
            "a",
            "Ida Lund",
            "EMAIL:ida@example.org\nTEL:0151 1234567\nX-RING:bells",
        ),
    );
    kit.phone_adds(
        "b",
        &card(
            "b",
            "I. Lund",
            "EMAIL:IDA@example.org\nORG:Werft\nNOTE:oboe\nX-BOAT:Gull",
        ),
    );
    kit.phone_adds(
        "c",
        &card("c", "Lund Ida", "TEL:+49 151 1234567\nCATEGORIES:Crew"),
    );
    kit.phone_adds("d", &card("d", "Ben Cole", ""));
    let found = kit.props("/merge")["suggestions"].clone();
    assert_eq!(found["total"], 1);
    let ids: Vec<Value> = found["groups"][0]["members"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| one["id"].clone())
        .collect();
    assert_eq!(ids.len(), 3);
    assert_eq!(kit.post("/merge", json!({"ids": ids})), Answer::Done);
    assert_eq!(kit.names("/").len(), 2);
    let id = kit.id("Ida Lund");
    let fields = kit.person(id)["fields"].clone();
    assert_eq!(fields["company"], "Werft");
    assert_eq!(fields["notes"], "oboe");
    assert_eq!(fields["labels"], json!(["Crew"]));
    assert_eq!(fields["emails"].as_array().map(Vec::len), Some(1));
    assert_eq!(fields["phones"].as_array().map(Vec::len), Some(1));
    let book = kit.book();
    let stored = kit.stored(&book).join("");
    assert!(stored.contains("X-RING:bells") && stored.contains("X-BOAT:Gull"));
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    kit.post("/undo", json!({"step": step}));
    assert_eq!(kit.names("/").len(), 4);
}

#[test]
fn a_suggestion_can_be_put_aside_and_brought_back() {
    let mut kit = Kit::start();
    let one = kit.create(json!({"name": "Ida Lund"}));
    let two = kit.create(json!({"name": "ida lund"}));
    let total = |kit: &mut Kit| kit.props("/merge")["suggestions"]["total"].clone();
    let dismissed = |kit: &mut Kit| kit.props("/merge")["suggestions"]["dismissed"].clone();
    assert_eq!(total(&mut kit), 1);
    kit.post("/merge/dismiss", json!({"ids": [one, two]}));
    assert_eq!(total(&mut kit), 0);
    assert_eq!(dismissed(&mut kit), true);
    kit.delete("/merge/dismiss", json!({}));
    assert_eq!(total(&mut kit), 1);
    kit.post("/merge/all", json!({}));
    assert_eq!(kit.names("/").len(), 1);
    assert_eq!(dismissed(&mut kit), false);
}

#[test]
fn chosen_contacts_are_merged_with_the_chosen_name() {
    let mut kit = Kit::start();
    let one = kit.create(json!({"name": "Ida Lund", "job": "Cook"}));
    let two = kit
        .create(json!({"name": "Ida Holm", "job": "Pilot", "notes": "much longer than the other"}));
    let group = kit.props(&format!("/merge/chosen?ids={one},{two}"))["group"].clone();
    assert_eq!(group["members"][0]["id"], two);
    let choice = json!({"ids": [one, two], "keep": two, "choose": {"name": one, "job": one}});
    assert_eq!(
        kit.post("/merge/chosen", choice),
        Answer::Redirect(format!("/c/{two}"))
    );
    let fields = kit.person(two)["fields"].clone();
    assert_eq!(
        (&fields["name"], &fields["job"]),
        (&json!("Ida Lund"), &json!("Cook"))
    );
    assert!(is_refused(&kit.get(&format!("/merge/chosen?ids={two}"))));
}

fn suggested(kit: &mut Kit) -> Vec<(bool, Vec<String>)> {
    let found = kit.props("/merge")["suggestions"]["groups"].clone();
    let groups = found.as_array().cloned().unwrap_or_default();
    let names = |group: &Value| {
        let members = group["members"].as_array().cloned().unwrap_or_default();
        let names = members.iter().filter_map(|one| one["name"].as_str());
        let mut names: Vec<String> = names.map(str::to_owned).collect();
        names.sort();
        names
    };
    let read = |group: &Value| (group["sure"] == true, names(group));
    groups.iter().map(read).collect()
}

#[test]
fn people_who_share_a_telephone_are_not_taken_for_one() {
    let mut kit = Kit::start();
    kit.phone_adds("a", &card("a", "Ada Berg", "TEL:030 555 0101"));
    kit.phone_adds("b", &card("b", "Ben Berg", "TEL:+49 30 555 0101"));
    assert_eq!(suggested(&mut kit), []);
    kit.phone_adds("c", &card("c", "Ada Berg", "TEL:030 555 0101"));
    kit.phone_adds("d", &card("d", "", "TEL:030 555 0101"));
    let found = suggested(&mut kit);
    assert_eq!(found.len(), 1);
    assert!(found[0].0 && !found[0].1.contains(&"Ben Berg".to_owned()));
}

#[test]
fn one_address_with_two_names_is_suggested_but_never_merged_unseen() {
    let mut kit = Kit::start();
    let mail = |name: &str, uid: &str, mail: &str| card(uid, name, &format!("EMAIL:{mail}"));
    kit.phone_adds("a", &mail("Robert Smith", "a", "bob@example.org"));
    kit.phone_adds("b", &mail("Bob Smith", "b", "bob@example.org"));
    kit.phone_adds("c", &mail("Ida Lund", "c", "ida@example.org"));
    kit.phone_adds("d", &mail("I. Lund", "d", "ida@example.org"));
    let found = suggested(&mut kit);
    let of = |names: [&str; 2]| names.map(str::to_owned).to_vec();
    let bobs = (false, of(["Bob Smith", "Robert Smith"]));
    assert_eq!(found, [(true, of(["I. Lund", "Ida Lund"])), bobs.clone()]);
    let counts = kit.props("/merge")["suggestions"].clone();
    assert_eq!((&counts["total"], &counts["sure"]), (&json!(2), &json!(1)));
    kit.post("/merge/all", json!({}));
    assert_eq!(kit.names("/").len(), 3);
    assert_eq!(suggested(&mut kit), [bobs]);
}

#[test]
fn a_double_is_found_however_the_two_came_to_share_something() {
    let mut kit = Kit::start();
    kit.phone_adds("a", &card("a", "Ida Lund", "EMAIL:ida@example.org"));
    kit.phone_adds("b", &card("b", "I. Lund", "EMAIL:other@example.org"));
    assert_eq!(suggested(&mut kit), []);
    kit.phone_changes("b", |text| Some(text.replace("other@", "ida@")));
    assert_eq!(suggested(&mut kit).len(), 1);
    kit.phone_changes("b", |text| Some(text.replace("ida@", "other@")));
    assert_eq!(suggested(&mut kit), []);
}
