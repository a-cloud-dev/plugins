use acloud::Error;
use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::serde_json::{Value, from_str, json};

use crate::kit::{Kit, Right};

const EARLIER: &str = include_str!("../migrations/0013_leftovers.sql");

fn used(kit: &mut Kit) {
    let id = kit.create(json!({"name": "Ida Lund"}));
    let book = kit.book();
    for person in ["2", "3"] {
        kit.share(&book, person, Right::View);
    }
    kit.ben().put("/hidden", json!({"ids": [id], "on": true}));
    kit.app.sign_in("3", "Cleo Diaz");
    kit.put("/hidden", json!({"ids": [id], "on": true}));
}

fn left_of(kit: &mut Kit, person: &str) -> Vec<String> {
    let schema: Value = from_str(include_str!("../migrations/schema.json")).unwrap();
    let tables = schema["tables"].as_array().unwrap();
    let owned = tables.iter().flat_map(|table| {
        let columns = table["columns"].as_array().unwrap().iter();
        let owner = columns.filter_map(|column| column["name"].as_str());
        let owner = owner.filter(|name| ["person", "owner"].contains(name));
        owner.map(|owner| (table["name"].as_str().unwrap(), owner))
    });
    let owned: Vec<(&str, &str)> = owned.collect();
    let left = kit.app.run(|| {
        let mut left = Vec::new();
        for (table, owner) in owned {
            let count = format!("SELECT count(*) FROM \"{table}\" WHERE \"{owner}\" = $1");
            let count = statement(count.leak()).bind(person.to_owned());
            if count.one::<(i64,)>()? != Some((0,)) {
                left.push(table.to_owned());
            }
        }
        Ok::<_, Error>(left)
    });
    left.unwrap()
}

#[test]
fn hidden_contacts_of_others_go_with_the_person_and_only_theirs() {
    let mut kit = Kit::start();
    used(&mut kit);
    assert_eq!(left_of(&mut kit, "2"), ["address_book", "hidden"]);

    kit.app.deliver(PERSON_REMOVED, "2").unwrap();

    assert_eq!(left_of(&mut kit, "2"), [""; 0]);
    assert_eq!(left_of(&mut kit, "3"), ["address_book", "hidden"]);
}

#[test]
fn what_people_removed_earlier_left_behind_goes_and_nothing_else() {
    let mut kit = Kit::start();
    used(&mut kit);
    let gone = "DELETE FROM address_book WHERE owner = '2'";
    kit.app.run(|| statement(gone).execute()).unwrap();
    kit.app.stand_ins().people.clear();

    let earlier = EARLIER.trim().trim_end_matches(';');
    kit.app.run(|| statement(earlier).execute()).unwrap();

    assert_eq!(left_of(&mut kit, "2"), [""; 0]);
    assert_eq!(left_of(&mut kit, "3"), ["address_book", "hidden"]);
}
