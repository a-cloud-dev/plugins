use crate::dav::{BOOK, count, sync, token};
use crate::kit::{Kit, Right, card, value};
use acloud::db::statement;
use acloud::serde_json::{Value, json};
use contacts::shelf;

const DOT: &str = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

#[track_caller]
fn undo(kit: &mut Kit) {
    let step = kit.props("/")["frame"]["undo"]["step"].clone();
    let done = value(kit.post("/undo", json!({"step": step})));
    assert_eq!(done["skipped"], 0);
}

#[track_caller]
fn restore_all(kit: &mut Kit) {
    let rows = kit.props("/bin")["events"]["rows"].clone();
    let rows = rows.as_array().cloned().unwrap_or_default();
    let ids: Vec<Value> = rows.iter().map(|row| row["id"].clone()).collect();
    let done = value(kit.post("/restore", json!({"ids": ids})));
    assert_eq!(done["restored"], ids.len());
}

#[test]
fn an_undone_deletion_leaves_everything_as_it_was() {
    let mut kit = Kit::start();
    kit.post(
        "/c",
        json!({"fields": {"name": "Ida Lund", "job": "Cook"}, "photo": DOT}),
    );
    let id = kit.id("Ida Lund");
    let book = kit.book();
    kit.share(&book, "2", Right::Edit);
    kit.put("/labels/apply", json!({"ids": [id], "add": ["Choir"]}));
    kit.put("/star", json!({"ids": [id], "on": true}));
    let past = kit.data(&format!("/c/{id}/history"))["total"].as_i64();
    kit.post("/delete", json!({"ids": [id]}));
    assert!(kit.is_gone(&format!("/c/{id}")));
    undo(&mut kit);
    let person = kit.person(id);
    assert_eq!(person["photo"], true);
    let fields = &person["fields"];
    assert_eq!(
        (&fields["job"], &fields["starred"]),
        (&json!("Cook"), &json!(true))
    );
    assert_eq!(fields["labels"], json!(["Choir"]));
    assert_eq!(kit.names("/?label=Choir"), ["Ida Lund"]);
    let now = kit.data(&format!("/c/{id}/history"))["total"].as_i64();
    assert_eq!(now, past.map(|past| past + 2));
    assert_eq!(kit.ben().person(id)["fields"]["name"], "Ida Lund");
}

#[test]
fn several_come_back_each_to_its_own_address_by_undo_and_out_of_the_bin() {
    let mut kit = Kit::start();
    let names = ["Ida Lund", "Ben Cole", "Mia Moor"];
    let ids = names.map(|name| kit.create(json!({"name": name})));
    let stand = |kit: &mut Kit| {
        for (id, name) in ids.iter().zip(names) {
            assert_eq!(kit.person(*id)["fields"]["name"], name);
        }
    };
    kit.post("/delete", json!({"ids": ids}));
    undo(&mut kit);
    stand(&mut kit);
    kit.post("/delete", json!({"ids": ids}));
    kit.create(json!({"name": "New One"}));
    restore_all(&mut kit);
    stand(&mut kit);
}

#[test]
fn a_hidden_contact_is_still_hidden_after_an_undone_deletion() {
    let mut kit = Kit::start();
    let id = kit.create(json!({"name": "Ida Lund"}));
    kit.put("/hidden", json!({"ids": [id], "on": true}));
    kit.post("/delete", json!({"ids": [id]}));
    undo(&mut kit);
    assert!(kit.names("/").is_empty());
    assert_eq!(kit.names("/?view=hidden"), ["Ida Lund"]);
}

#[test]
fn a_phone_sees_the_contact_again_under_the_name_it_gave() {
    let mut kit = Kit::start();
    let text = card("p1", "Ida Lund", "");
    kit.put_card("ABCD-77.vcf", &text);
    let id = kit.id("Ida Lund");
    let href = format!("{BOOK}ABCD-77.vcf");
    let before = token(&kit.report(BOOK, &sync("")));
    kit.post("/delete", json!({"ids": [id]}));
    let between = kit.report(BOOK, &sync(&before));
    assert!(
        between.contains(&href) && between.contains("404 Not Found"),
        "{between}"
    );
    undo(&mut kit);
    assert_eq!(kit.person(id)["fields"]["name"], "Ida Lund");
    let synced = kit.report(BOOK, &sync(&token(&between)));
    let slept = kit.report(BOOK, &sync(&before));
    for told in [synced, slept] {
        assert_eq!(count(&told, "<d:response>"), 1, "{told}");
        assert!(
            told.contains(&href) && told.contains("<d:getetag>"),
            "{told}"
        );
        assert!(!told.contains("404 Not Found"), "{told}");
    }
    assert_eq!(kit.dav("GET", &href, &[], "").status, 200);
}

#[test]
fn an_address_in_use_is_never_given_twice() {
    let mut kit = Kit::start();
    kit.phone_adds("p1", &card("p1", "Ida Lund", ""));
    let id = kit.id("Ida Lund");
    kit.post("/books", json!({"name": "Harbour"}));
    let books = kit.props("/books")["frame"]["books"].clone();
    kit.post("/move", json!({"ids": [id], "book": books[1]["id"]}));
    kit.phone_adds("p1", &card("p1", "Ida Lund", ""));
    assert_eq!(kit.person(id)["book"], books[1]["id"]);
    assert_eq!(kit.names("/"), ["Ida Lund", "Ida Lund"]);
}

#[test]
fn a_contact_with_a_large_picture_comes_back_whole() {
    let mut kit = Kit::start();
    let picture = format!("PHOTO;ENCODING=b;TYPE=JPEG:/9j/{}\n", "A".repeat(600_000));
    kit.phone_adds("p1", &card("p1", "Ida Lund", &picture));
    let id = kit.id("Ida Lund");
    let book = kit.book();
    assert_eq!(kit.person(id)["photo"], true);
    let whole = |kit: &mut Kit| kit.stored(&book)[0].replace("\r\n ", "");
    let before = whole(&mut kit);
    kit.post("/delete", json!({"ids": [id]}));
    undo(&mut kit);
    assert_eq!(kit.person(id)["photo"], true);
    assert!(whole(&mut kit) == before);
}

#[test]
fn a_mark_of_hiding_goes_once_its_contact_cannot_come_back() {
    let mut kit = Kit::start();
    let marks = |kit: &mut Kit| {
        let count = || statement("SELECT count(*) FROM hidden").one::<(i64,)>();
        kit.app.run(count).expect("a number").map(|(count,)| count)
    };
    let id = kit.create(json!({"name": "Ida Lund"}));
    kit.put("/hidden", json!({"ids": [id], "on": true}));
    kit.post("/delete", json!({"ids": [id]}));
    kit.app.run(shelf::forget_old).expect("tidied");
    assert_eq!(marks(&mut kit), Some(1));
    let age = || statement("UPDATE gone SET at = now() - interval '91 days'").execute();
    kit.app.run(age).expect("older");
    kit.app.run(shelf::forget_old).expect("tidied");
    assert_eq!(marks(&mut kit), Some(0));
}
