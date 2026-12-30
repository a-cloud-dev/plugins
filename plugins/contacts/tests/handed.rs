use acloud::ErrorKind;
use acloud::db::statement;
use acloud::events::platform::{PERSON_REMOVED, THING_DELETED};
use acloud::farewell::GivenTo;
use acloud::serde_json::json;
use acloud::testing::LeftThing;

use crate::dav::{HOME, Reply, sync, token};
use crate::kit::{Kit, Right, card};

const OLD: &str = "/remote.php/dav/addressbooks/users/ada/contacts_shared_by_2/";

fn team() -> GivenTo {
    GivenTo::TeamFolder("3".to_owned())
}

fn bens(kit: &mut Kit) -> String {
    kit.ben().create(json!({"name": "Ida Lund"}));
    kit.phone_adds("secret", &card("secret", "Tom Hush", "CLASS:PRIVATE"));
    let book = kit.book();
    kit.ada();
    book
}

fn leave(kit: &mut Kit, given_to: GivenTo) {
    kit.app.stand_ins().remove_person("2", given_to);
    kit.app.deliver(PERSON_REMOVED, "2").unwrap();
}

fn waiting(kit: &mut Kit) -> LeftThing {
    let mut left = kit.app.stand_ins().left();
    assert_eq!(left.len(), 1, "{left:?}");
    left.remove(0)
}

fn count(kit: &mut Kit, table: &'static str) -> i64 {
    let count = || statement(table).one::<(i64,)>();
    kit.app.run(count).unwrap().unwrap().0
}

#[test]
fn a_book_nobody_was_chosen_for_waits_and_goes_whole_to_whom_an_administrator_names() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    leave(&mut kit, team());
    let left = waiting(&mut kit);
    assert_eq!((left.kind.as_str(), &left.id), ("address_book", &book));
    assert!(left.size.is_some_and(|size| size > 0));
    assert!(kit.ada().names("/").is_empty());

    kit.app.hand_over_left("address_book", &book, "3").unwrap();

    kit.app.sign_in("3", "Cleo Diaz");
    assert_eq!(kit.names("/"), ["Ida Lund", "Tom Hush"]);
    let own = kit
        .shelves()
        .into_iter()
        .filter(|one| one.right == Right::Owner);
    assert_eq!(own.count(), 2);
    assert!(kit.ada().names("/").is_empty());
}

#[test]
fn a_waiting_book_is_deleted_when_an_administrator_says_so_and_deleting_again_is_harmless() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    leave(&mut kit, team());
    kit.app.delete_left("address_book", &book).unwrap();
    let again = || contacts::shelf::discard(book.parse()?);
    kit.app.run(again).unwrap();
    assert_eq!(count(&mut kit, "SELECT count(*) FROM card"), 0);
    let gone = "SELECT count(*) FROM address_book WHERE owner = ''";
    assert_eq!(count(&mut kit, gone), 0);
}

#[test]
fn private_contacts_of_a_shared_book_wait_on_their_own_and_nobody_sees_them() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.ben().share(&book, "1", Right::Manage);
    leave(&mut kit, team());
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
    let left = waiting(&mut kit);
    assert_eq!(left.kind, "private_side");
    assert_eq!(left.name, "Contacts (private)");

    kit.app.deliver(PERSON_REMOVED, "2").unwrap();
    assert_eq!(waiting(&mut kit), left);
    kit.app
        .hand_over_left("private_side", &left.id, "3")
        .unwrap();

    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
    kit.app.sign_in("3", "Cleo Diaz");
    assert_eq!(kit.names("/"), ["Tom Hush"]);
}

#[test]
fn deleting_waiting_private_contacts_leaves_the_shared_book_alone() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.ben().share(&book, "1", Right::Manage);
    leave(&mut kit, team());
    let left = waiting(&mut kit);
    kit.app.delete_left("private_side", &left.id).unwrap();
    assert_eq!(count(&mut kit, "SELECT count(*) FROM card"), 1);
    assert_eq!(kit.ada().names("/"), ["Ida Lund"]);
}

#[test]
fn an_heir_who_had_a_share_keeps_the_address_and_is_told_what_was_private() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.ben().share(&book, "1", Right::Manage);
    kit.ada();
    let before = kit.report(OLD, &sync(""));
    assert!(!before.contains("secret"));

    leave(&mut kit, GivenTo::Person("1".to_owned()));

    let news = kit.ada().report(OLD, &sync(&token(&before)));
    assert!(news.contains("secret.vcf"), "{news}");
    let home = kit.propfind(HOME, "1", "");
    assert!(home.contains(OLD) && home.contains("Contacts 2"), "{home}");
    let path = format!("{HOME}contacts/ida.vcf");
    let written = card("ida", "Ida Holm", "");
    assert_eq!(kit.dav("PUT", &path, &[], &written).status, 201);
    let to = format!("{OLD}ida.vcf");
    let answer = kit.dav("MOVE", &path, &[("Destination", &to)], "");
    assert_eq!(answer.status, 201, "{}", answer.text());
}

#[test]
fn a_book_without_an_owner_keeps_the_address_the_others_know() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.ben().share(&book, "1", Right::Edit);
    let before = token(&kit.ada().report(OLD, &sync("")));
    leave(&mut kit, GivenTo::Nobody);
    let news = kit.ada().report(OLD, &sync(&before));
    assert_eq!(token(&news), before);
    let secret = kit.dav("GET", &format!("{OLD}secret.vcf"), &[], "");
    assert_eq!(secret.status, 404);
    let write = card("new", "Mia Moor", "");
    let answer = kit.dav("PUT", &format!("{OLD}new.vcf"), &[], &write);
    assert_eq!(answer.status, 201, "{}", answer.text());
}

#[test]
fn a_book_for_somebody_who_is_disabled_waits_for_an_administrator() {
    let mut kit = Kit::start();
    let book = bens(&mut kit);
    kit.app.sign_in("3", "Cleo Diaz");
    kit.book();
    kit.app.stand_ins().send_away("3");
    leave(&mut kit, GivenTo::Person("3".to_owned()));
    assert_eq!(waiting(&mut kit).id, book);
    let owned = "SELECT count(*) FROM address_book WHERE owner = '3'";
    assert_eq!(count(&mut kit, owned), 1);
}

#[test]
fn a_decision_about_a_kind_nobody_knows_is_not_called_done() {
    let mut kit = Kit::start();
    let heard = kit.app.deliver(THING_DELETED, "1");
    assert_eq!(heard.unwrap_err().kind(), ErrorKind::Internal);
}

#[test]
fn books_given_on_again_and_again_are_counted_on() {
    let mut kit = Kit::start();
    let first = bens(&mut kit);
    leave(&mut kit, GivenTo::Person("1".to_owned()));
    kit.app.sign_in("3", "Cleo Diaz");
    kit.create(json!({"name": "Mia Moor"}));
    let second = kit.book();
    let rename = "UPDATE address_book SET name = 'Contacts 2' WHERE owner = '3'";
    kit.app.run(|| statement(rename).execute()).unwrap();
    kit.app
        .stand_ins()
        .remove_person("3", GivenTo::Person("1".to_owned()));
    kit.app.deliver(PERSON_REMOVED, "3").unwrap();
    let names: Vec<_> = kit.ada().shelves().into_iter().collect();
    let called = |id: &str| names.iter().find(|one| one.id == id).map(|one| &*one.name);
    assert_eq!(called(&first), Some("Contacts 2"));
    assert_eq!(called(&second), Some("Contacts 3"));
}

#[test]
fn an_empty_book_bothers_neither_an_administrator_nor_an_heir() {
    for given_to in [team(), GivenTo::Person("1".to_owned())] {
        let mut kit = Kit::start();
        kit.ben().book();
        kit.ada().book();
        leave(&mut kit, given_to);
        assert_eq!(kit.app.stand_ins().left(), []);
        let books = "SELECT count(*) FROM address_book";
        assert_eq!(count(&mut kit, books), 1);
        assert!(kit.app.stand_ins().notifications.is_empty());
    }
}

#[test]
fn a_book_with_only_deleted_contacts_still_waits() {
    let mut kit = Kit::start();
    let id = kit.ben().create(json!({"name": "Ida Lund"}));
    kit.post("/delete", json!({"ids": [id]}));
    leave(&mut kit, team());
    assert_eq!(waiting(&mut kit).kind, "address_book");
}
