use acloud::Error;
use acloud::db::statement;
use acloud::events::platform::PERSON_REMOVED;
use acloud::farewell::GivenTo;
use acloud::serde_json::{Value, from_str, json};
use contacts::shelf::Party;

use crate::kit::{Kit, Right, card};

#[path = "../../../kit/marked.rs"]
mod marked;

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

    leave(&mut kit, GivenTo::Nobody);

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

fn leave(kit: &mut Kit, given_to: GivenTo) {
    kit.app.stand_ins().remove_person("2", given_to);
    kit.app.deliver(PERSON_REMOVED, "2").unwrap();
}

fn bens(kit: &mut Kit) -> String {
    kit.ben().create(json!({"name": "Ida Lund"}));
    kit.phone_adds("secret", &card("secret", "Tom Hush", "CLASS:PRIVATE"));
    let book = kit.book();
    kit.ada();
    book
}

#[test]
fn a_book_goes_to_who_was_chosen_with_what_was_private() {
    let mut kit = Kit::start();
    bens(&mut kit);
    leave(&mut kit, GivenTo::Person("1".to_owned()));
    assert_eq!(left_of(&mut kit, "2"), [""; 0]);
    kit.ada();
    assert_eq!(kit.names("/"), ["Ida Lund", "Tom Hush"]);
    let books = kit.props("/books")["frame"]["books"].clone();
    let roles: Vec<&str> = books
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["role"].as_str().unwrap())
        .collect();
    let called: Vec<&Value> = books
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["name"])
        .collect();
    assert_eq!(called, ["Contacts", "Contacts 2"]);
    assert_eq!(roles, ["owner", "owner"]);
    let usual: Vec<&Value> = books
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["usual"])
        .collect();
    assert_eq!(usual, [&json!(true), &json!(false)]);
}

#[test]
fn a_shared_book_stays_with_the_others_and_shows_nobody_what_was_private() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.ben().share(&book, "1", Right::Manage);
    kit.share(&book, "3", Right::View);
    leave(&mut kit, GivenTo::Nobody);
    kit.app.sign_in("3", "Cleo Diaz");
    assert_eq!(kit.names("/"), ["Ida Lund"]);
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
    assert_eq!(role_of(&mut kit, &book), "manage");
    assert_eq!(kept(&mut kit), 2, "what is private is kept");
    assert_eq!(kit.app.stand_ins().left()[0].kind, "private_side");
}

fn role_of(kit: &mut Kit, book: &str) -> String {
    let books = kit.props("/books")["frame"]["books"].clone();
    let found = books
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == book);
    found.unwrap()["role"].as_str().unwrap().to_owned()
}

#[test]
fn a_book_the_chosen_person_may_not_get_stays_with_who_has_it() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.ben().share(&book, "1", Right::View);
    leave(&mut kit, GivenTo::Person("99".to_owned()));
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
    assert_eq!(role_of(&mut kit, &book), "view");
    assert_eq!(
        kept(&mut kit),
        2,
        "what is private waits for an administrator"
    );
    assert_eq!(kit.app.stand_ins().left()[0].kind, "private_side");
}

#[test]
fn a_book_a_group_manages_outlives_everyone_who_took_it_over() {
    let mut kit = Kit::start();
    kit.app.stand_ins().add_group("21", "Office", &["1", "3"]);
    let book = bens(&mut kit);
    kit.ben().share_with_group(&book, "21", Right::Manage);
    leave(&mut kit, GivenTo::Nobody);
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
    kit.app.stand_ins().remove_person("1", GivenTo::Nobody);
    kit.app.deliver(PERSON_REMOVED, "1").unwrap();
    kit.app.sign_in("3", "Cleo Diaz");
    assert_eq!(kit.names("/"), ["Ida Lund"]);
}

#[test]
fn a_book_nobody_else_has_is_kept_when_nobody_was_chosen_until_an_administrator_deletes_it() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    leave(&mut kit, GivenTo::Nobody);
    assert_eq!(kept(&mut kit), 2);
    let left = kit.app.stand_ins().left();
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(
        (left[0].kind.as_str(), &left[0].id),
        ("address_book", &book)
    );
    assert!(kit.ada().names("/").is_empty());
    kit.app.delete_left("address_book", &book).unwrap();
    assert_eq!(kept(&mut kit), 0);
}

fn kept(kit: &mut Kit) -> i64 {
    let count = || statement("SELECT count(*) FROM card").one::<(i64,)>();
    kit.app.run(count).unwrap().unwrap().0
}

#[test]
fn a_right_that_no_share_names_as_a_rule_gives_it_makes_nobody_the_owner() {
    let mut kit = Kit::start();
    kit.create(json!({"name": "Ida Lund"}));
    kit.phone_adds("secret", &card("secret", "Tom Hush", "CLASS:PRIVATE"));
    let book = kit.book();
    let wait = || statement("UPDATE address_book SET owner = ''").execute();
    kit.app.run(wait).unwrap();
    assert_eq!(role_of(&mut kit, &book), "manage");
    assert_eq!(kit.names("/"), ["Ida Lund"]);
}

#[test]
fn a_waiting_book_shared_with_everyone_belongs_to_no_visitor() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.ben().share_with(&book, &Party::Everyone, Right::Manage);
    leave(&mut kit, GivenTo::Nobody);
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
    assert_eq!(role_of(&mut kit, &book), "manage");
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut kit = Kit::start();
    marked::all_marked_rows_go(&mut kit.app, ["2", "3"], &marked::Apart::default(), |app| {
        app.stand_ins().remove_person("2", GivenTo::Nobody);
        app.deliver(PERSON_REMOVED, "2").expect("it is heard");
        app.run_jobs().expect("the jobs run");
    })
    .expect("every table is asked");
}
