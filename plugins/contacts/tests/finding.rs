use crate::kit::{Kit, Right, card};
use acloud::serde_json::json;
use contacts::tables::AddressBook;

fn found(kit: &mut Kit, words: &str) -> Vec<(String, String)> {
    let hits = kit.app.run(|| acloud::search::find(words, None, 50));
    let hits = hits.expect("an answer").into_iter();
    hits.map(|hit| (hit.title, hit.path)).collect()
}

fn titles(kit: &mut Kit, words: &str) -> Vec<String> {
    found(kit, words).into_iter().map(|one| one.0).collect()
}

fn ida() -> acloud::serde_json::Value {
    json!({
        "name": "Ida Lund", "company": "Nordlicht Reederei", "job": "Pilot",
        "emails": [{"label": "work", "value": "ida.lund@example.com"}],
        "phones": [{"label": "mobile", "value": "+49 1555 0117915"}],
        "labels": ["Choir"], "notes": "Plays the cello"
    })
}

#[test]
fn the_cloud_finds_a_contact_by_all_that_is_known() {
    let mut kit = Kit::start();
    let id = kit.create(ida());
    let there = [("Ida Lund".to_owned(), format!("/c/{id}"))];
    for words in [
        "Lund",
        "Nordlicht",
        "Pilot",
        "Choir",
        "cello",
        "example.com",
        "ida.lund@example.com",
        "+49 1555 0117915",
        "004915550117915",
        "01555 0117915",
        "015550117915",
        "0155 50117915",
    ] {
        assert_eq!(found(&mut kit, words), there, "{words}");
    }
    kit.put(&format!("/c/{id}"), json!({"patch": {"company": "Hafen"}}));
    assert!(titles(&mut kit, "Nordlicht").is_empty());
    assert_eq!(titles(&mut kit, "Hafen"), ["Ida Lund"]);
}

#[test]
fn only_who_sees_the_book_finds_and_a_lost_right_ends_at_once() {
    let mut kit = Kit::start();
    kit.create(ida());
    let book = kit.book();
    assert!(titles(kit.ben(), "Lund").is_empty());
    kit.ada();
    let share = kit.share(&book, "2", Right::View);
    assert_eq!(titles(kit.ben(), "Lund"), ["Ida Lund"]);
    kit.ada();
    kit.delete(&format!("/books/{book}/shares/{share}"), json!({}));
    assert!(titles(kit.ben(), "Lund").is_empty());
    assert_eq!(titles(kit.ada(), "Lund"), ["Ida Lund"]);
}

#[test]
fn what_is_deleted_private_or_moved_is_found_as_it_is_seen() {
    let mut kit = Kit::start();
    let id = kit.create(ida());
    let first = kit.book();
    kit.post("/books", json!({"name": "Club"}));
    let club = kit.shelves().into_iter().find(|one| one.id != first);
    let club = club.expect("the second book").id;
    kit.share(&club, "2", Right::View);
    assert!(titles(kit.ben(), "Lund").is_empty());
    kit.ada().post("/move", json!({"ids": [id], "book": club}));
    assert_eq!(titles(kit.ben(), "Lund"), ["Ida Lund"]);
    kit.ada().post("/delete", json!({"ids": [id]}));
    assert!(titles(&mut kit, "Lund").is_empty());

    kit.phone_adds("secret", &card("secret", "Tom Hush", "CLASS:PRIVATE"));
    assert!(titles(&mut kit, "Hush").is_empty());
}

#[test]
fn a_lost_index_is_read_again_page_by_page() {
    let mut kit = Kit::start();
    for name in ["Ada Lund", "Ben Lund", "Cleo Lund"] {
        kit.create(json!({"name": name}));
    }
    kit.phone_adds("secret", &card("secret", "Tom Hush", "CLASS:PRIVATE"));
    let first = kit.app.search_entries(None, 2).expect("a page");
    assert_eq!(first.entries.len(), 2);
    let last = kit.app.search_entries(first.next, 2).expect("a page");
    let titles: Vec<&str> = last.entries.iter().map(|one| one.title.as_str()).collect();
    assert_eq!((titles, last.next), (vec!["Cleo Lund"], None));
}

#[test]
fn a_book_and_its_rights_find_each_other_again() {
    let mut kit = Kit::start();
    kit.create(ida());
    let book = kit.book();
    let known: acloud::Id = book.parse().expect("a number");
    let item = AddressBook::item(known);
    kit.app
        .run(|| item.unregister())
        .expect("the rights are lost");
    assert!(titles(&mut kit, "Lund").is_empty());
    kit.get("/");
    kit.app.run_jobs().expect("the jobs run");
    kit.share(&book, "2", Right::View);
    assert_eq!(titles(kit.ben(), "Lund"), ["Ida Lund"]);
}

#[test]
fn a_deleted_book_is_found_by_nobody() {
    let mut kit = Kit::start();
    kit.post("/books", json!({"name": "Club"}));
    let first = kit.book();
    let club = kit.shelves().into_iter().find(|one| one.id != first);
    let club = club.expect("the second book").id;
    kit.create_in(&club, ida());
    kit.share(&club, "2", Right::View);
    assert_eq!(titles(kit.ben(), "Lund"), ["Ida Lund"]);
    kit.ada()
        .delete(&format!("/books/{club}"), json!({"name": "Club"}));
    assert!(titles(&mut kit, "Lund").is_empty() && titles(kit.ben(), "Lund").is_empty());
}
