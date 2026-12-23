use crate::made::{act, again, ask, desk, found, pages, stream};
use pdf_editor::Desk;
use serde_json::json;

#[test]
fn a_password_locks_the_file() {
    let mut desk = desk(pages(&["Locked words"]));
    act(
        &mut desk,
        json!({ "on": "file", "do": "protect", "open": "open-me", "change": "change-me", "print": "low", "allow": "comment", "copy": false }),
    );
    let saved = desk.save().unwrap();
    let refused = |password| {
        Desk::open("a.pdf", saved.clone(), password, "Ada")
            .err()
            .unwrap()
    };
    assert_eq!(refused(None), "password_needed");
    assert_eq!(refused(Some("nothing")), "password_wrong");
    let mut reader = Desk::open("a.pdf", saved.clone(), Some("open-me"), "Ada").unwrap();
    assert_eq!(found(&mut reader, 0, "Locked words").len(), 1);
    let allows = reader.view().unwrap()["state"]["allows"].clone();
    assert_eq!(
        (&allows["change"], &allows["comment"], &allows["copy"]),
        (&json!(false), &json!(true), &json!(false))
    );
    let view = reader.unlock("change-me").unwrap();
    assert_eq!(view["state"]["allows"]["protect"], true);
}

#[test]
fn a_damaged_file_is_refused_with_words() {
    let refused = Desk::open("a.pdf", b"not a pdf at all".to_vec(), None, "Ada")
        .err()
        .unwrap();
    assert!(refused.starts_with("damaged"), "{refused}");
    let mut cut = pages(&["Cut off", "file"]);
    cut.truncate(cut.len() - 120);
    let mut mended = crate::made::desk(cut);
    assert_eq!(found(&mut mended, 0, "Cut off").len(), 1);
}

#[test]
fn bookmarks_and_attachments_are_kept() {
    let mut desk = desk(pages(&["One", "Two"]));
    act(
        &mut desk,
        json!({ "on": "file", "do": "addBookmark", "index": 0, "title": "Second", "page": 1 }),
    );
    desk.act(
        &json!({ "on": "file", "do": "attach", "name": "notes.txt" }).to_string(),
        Some(b"plain".to_vec()),
    )
    .unwrap();
    let again = again(&desk);
    let view = again.view().unwrap();
    assert_eq!(view["bookmarks"][0]["title"], "Second");
    assert_eq!(view["bookmarks"][0]["to"]["page"], 1);
    assert_eq!(view["attachments"][0]["name"], "notes.txt");
    assert_eq!(again.attachment(0).unwrap(), b"plain");
}

#[test]
fn it_is_exported_shrunk_and_compared() {
    let mut desk = desk(pages(&["The rent is 900 euro\nand due monthly"]));
    let word = desk.export(r#"{"as":"docx"}"#).unwrap();
    assert!(word.starts_with(b"PK"));
    assert!(
        String::from_utf8(desk.export(r#"{"as":"txt"}"#).unwrap())
            .unwrap()
            .contains("900 euro")
    );
    assert!(
        desk.export(r#"{"as":"small"}"#)
            .unwrap()
            .starts_with(b"%PDF")
    );
    let found = desk
        .compare("old.pdf", pages(&["The rent is 850 euro\nand due monthly"]))
        .unwrap();
    assert_eq!(found["changes"].as_array().unwrap().len(), 1);
    assert_eq!(
        (
            &found["changes"][0]["before"],
            &found["changes"][0]["after"]
        ),
        (&json!("850"), &json!("900"))
    );
}

#[test]
fn saving_is_known_by_its_stamp() {
    let mut desk = desk(pages(&["One"]));
    assert_eq!(desk.view().unwrap()["state"]["changed"], false);
    act(
        &mut desk,
        json!({ "on": "file", "do": "about", "key": "Title", "value": "New" }),
    );
    let stamp = desk.stamp().unwrap();
    desk.kept(stamp);
    assert_eq!(desk.view().unwrap()["state"]["changed"], false);
    assert_eq!(desk.undo().unwrap()["view"]["state"]["changed"], true);
}

#[test]
fn a_hit_keeps_its_distance_to_the_next_line() {
    let page = stream(
        "BT /F1 14 Tf 72 700 Td (Chapter 4) Tj ET BT /F1 11 Tf 72 670 Td (doors open early) Tj ET",
    );
    let mut desk = desk(crate::made::one_page(page));
    let hits = ask(
        &mut desk,
        json!({ "ask": "find", "page": 0, "words": "Chapter 4" }),
    );
    let after = hits[0]["after"].as_str().unwrap();

    assert_eq!(after.trim_start(), "doors open early");
    assert!(after.starts_with(char::is_whitespace));
}
