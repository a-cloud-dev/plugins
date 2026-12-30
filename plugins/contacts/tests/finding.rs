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
}

#[test]
fn a_private_contact_is_found_by_its_owner_only() {
    let mut kit = Kit::start();
    kit.phone_adds("secret", &card("secret", "Tom Hush", "CLASS:PRIVATE"));
    let book = kit.book();
    kit.share(&book, "2", Right::Manage);
    assert_eq!(titles(&mut kit, "Hush"), ["Tom Hush"]);
    assert!(titles(kit.ben(), "Hush").is_empty());
    kit.ada();
    kit.phone_adds("open", &card("open", "Tom Loud", ""));
    assert_eq!(titles(kit.ben(), "Tom"), ["Tom Loud"]);
}

#[test]
fn a_number_without_a_country_is_found_by_the_usual_one_of_its_book() {
    let mut kit = Kit::start();
    for (name, number) in [
        ("Ada Berg", "+49 30 5550100"),
        ("Ben Holm", "0049 40 5550101"),
        ("Cleo Diaz", "+1 212 555 0199"),
        ("Ida Lund", "01555 0117915"),
    ] {
        kit.create(json!({"name": name, "phones": [{"label": "mobile", "value": number}]}));
    }
    for words in ["+4915550117915", "+49 1555 0117915", "015550117915"] {
        assert_eq!(titles(&mut kit, words), ["Ida Lund"], "{words}");
    }
}

#[test]
fn contacts_of_an_earlier_version_are_noted_again_once() {
    let mut kit = Kit::start();
    kit.create(ida());
    let old = "UPDATE card SET haystack = 'ida lund 4915550117915'";
    kit.app
        .run(|| acloud::db::statement(old).execute())
        .expect("an old card");
    let unnoted = "UPDATE address_book SET noted = 0";
    kit.app
        .run(|| acloud::db::statement(unnoted).execute())
        .expect("an old book");
    kit.app.run_job("renew", "null").expect("the job runs");
    kit.app.run_jobs().expect("the jobs run");
    for words in ["01555 0117915", "+4915550117915", "Nordlicht"] {
        assert_eq!(titles(&mut kit, words), ["Ida Lund"], "{words}");
    }
    let left = kit.app.run(|| {
        acloud::db::statement("SELECT count(*) FROM address_book WHERE noted < $1")
            .bind(i64::MAX)
            .one::<(i64,)>()
    });
    assert_eq!(left.expect("a number"), Some((0,)));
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
    assert_eq!(titles, ["Cleo Lund", "Tom Hush"]);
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
