use crate::made::{act, desk, found, has, pages, unpacked};
use pdf_editor::{Desk, Sent};
use serde_json::{Value, json};

struct Shelf {
    file: Vec<u8>,
    ends: usize,
    wholes: usize,
}

impl Shelf {
    fn new(file: &[u8]) -> Self {
        Self {
            file: file.to_vec(),
            ends: 0,
            wholes: 0,
        }
    }

    fn write(&mut self, sent: &Sent) {
        self.file.truncate(sent.kept);
        self.file.extend_from_slice(&sent.bytes);
        match sent.kept {
            0 => self.wholes += 1,
            _ => self.ends += 1,
        }
    }

    fn keep(&mut self, desk: &mut Desk) -> Sent {
        let sent = desk.send(false).unwrap();
        self.write(&sent);
        desk.kept(sent.stamp);
        sent
    }
}

struct Dice(u64);

impl Dice {
    fn throw(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }
}

fn note(text: &str) -> Value {
    json!({ "on": "comment", "do": "note", "page": 0, "at": [80, 90], "text": text })
}

fn all(desk: &Desk, what: &str) -> Vec<Value> {
    let view = desk.view().unwrap();
    view[what].as_array().unwrap().clone()
}

fn remove_first_comment(desk: &mut Desk) {
    if let Some(first) = all(desk, "comments").first() {
        let (page, index) = (&first["page"], &first["index"]);
        act(
            desk,
            json!({ "on": "comment", "do": "remove", "page": page, "index": index }),
        );
    }
}

fn change(desk: &mut Desk, dice: &mut Dice, at: usize) {
    let page = dice.throw(all(desk, "pages").len());
    let place = [60 + dice.throw(300), 80 + dice.throw(500)];
    match dice.throw(12) {
        0..=3 => act(
            desk,
            json!({ "on": "comment", "do": "note", "page": page, "at": place, "text": format!("Note {at}") }),
        ),
        4 | 5 => act(
            desk,
            json!({ "on": "content", "do": "addText", "page": page, "area": [place[0], place[1], 120, 30], "text": format!("Text {at}") }),
        ),
        6 => act(
            desk,
            json!({ "on": "sheet", "do": "turn", "pages": [page], "by": 90 }),
        ),
        7 => act(
            desk,
            json!({ "on": "file", "do": "addBookmark", "index": 0, "title": format!("Mark {at}"), "page": page }),
        ),
        8 => act(
            desk,
            json!({ "on": "file", "do": "about", "key": "Subject", "value": format!("About {at}") }),
        ),
        9 | 10 => desk.undo().unwrap_or_default(),
        _ => desk.redo().unwrap_or_default(),
    };
}

#[test]
fn fifty_changes_saved_by_their_ends_give_the_file_a_whole_save_gives() {
    for seed in 1..=8 {
        let start = pages(&["One", "Two", "Three", "Four"]);
        let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
        let mut dice = Dice(seed * 7919);
        for at in 0..50 {
            change(&mut desk, &mut dice, at);
            if at % 17 == 16 {
                remove_first_comment(&mut desk);
            }
            if at == 40 && seed % 2 == 0 {
                act(
                    &mut desk,
                    json!({ "on": "sheet", "do": "remove", "pages": [1] }),
                );
            }
            if dice.throw(3) == 0 {
                shelf.keep(&mut desk);
                assert!(shelf.file == desk.save().unwrap(), "seed {seed}, step {at}");
            }
        }
        shelf.keep(&mut desk);
        assert!(shelf.file == desk.save().unwrap(), "seed {seed}, the end");
        assert!(shelf.ends > 0, "seed {seed}");
        let again = crate::made::desk(shelf.file);
        for what in ["pages", "comments", "bookmarks"] {
            assert_eq!(all(&again, what).len(), all(&desk, what).len(), "{what}");
        }
    }
}

#[test]
fn only_what_is_new_is_sent() {
    let start = pages(&["One"]);
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    act(&mut desk, note("First"));
    assert_eq!(shelf.keep(&mut desk).kept, start.len());
    act(&mut desk, note("Second"));
    assert_eq!(shelf.keep(&mut desk).kept, start.len());
    assert!(shelf.file.starts_with(&start));
    assert_eq!(all(&crate::made::desk(shelf.file), "comments").len(), 2);
}

#[test]
fn a_whole_file_can_be_asked_for() {
    let start = pages(&["One"]);
    let mut desk = desk(start);
    act(&mut desk, note("First"));
    let sent = desk.send(true).unwrap();
    assert_eq!(sent.kept, 0);
    assert_eq!(sent.bytes, desk.save().unwrap());
}

fn holding(words: &str) -> Vec<u8> {
    let mut first = desk(pages(&["One", "Two"]));
    act(&mut first, note(words));
    act(
        &mut first,
        json!({ "on": "file", "do": "addBookmark", "index": 0, "title": words, "page": 0 }),
    );
    act(
        &mut first,
        json!({ "on": "content", "do": "addText", "page": 1, "area": [90, 300, 200, 30], "text": words }),
    );
    first
        .act(
            &json!({ "on": "file", "do": "attach", "name": "list.txt" }).to_string(),
            Some(words.as_bytes().to_vec()),
        )
        .unwrap();
    first.save().unwrap()
}

#[test]
fn what_was_removed_is_not_in_the_file_any_more() {
    let start = holding("Zebra42");
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    remove_first_comment(&mut desk);
    assert_eq!(shelf.keep(&mut desk).kept, 0);
    act(
        &mut desk,
        json!({ "on": "file", "do": "removeBookmark", "path": [0] }),
    );
    let key = all(&desk, "attachments")[0]["source"]["key"].clone();
    act(
        &mut desk,
        json!({ "on": "file", "do": "detach", "key": key }),
    );
    act(
        &mut desk,
        json!({ "on": "sheet", "do": "remove", "pages": [1] }),
    );
    shelf.keep(&mut desk);
    assert!(!has(&unpacked(&shelf.file), "Zebra42"));
    act(&mut desk, note("Later"));
    shelf.keep(&mut desk);
    assert!(!has(&unpacked(&shelf.file), "Zebra42"));
    assert_eq!(shelf.wholes, 3);
}

#[test]
fn a_smaller_file_is_new_and_holds_nothing_removed() {
    let start = holding("Zebra42");
    for form in ["small", "smallest"] {
        let mut desk = desk(start.clone());
        act(
            &mut desk,
            json!({ "on": "sheet", "do": "remove", "pages": [1] }),
        );
        remove_first_comment(&mut desk);
        act(
            &mut desk,
            json!({ "on": "file", "do": "removeBookmark", "path": [0] }),
        );
        let key = all(&desk, "attachments")[0]["source"]["key"].clone();
        act(
            &mut desk,
            json!({ "on": "file", "do": "detach", "key": key }),
        );
        let made = desk.export(&json!({ "as": form }).to_string()).unwrap();
        assert!(!has(&unpacked(&made), "Zebra42"), "{form}");
        assert!(!made.starts_with(&start), "{form}");
    }
}

#[test]
fn a_removed_picture_text_and_title_are_not_in_the_file_any_more() {
    let start = crate::redaction::picture();
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    act(
        &mut desk,
        json!({ "on": "content", "do": "picture", "page": 0, "index": 0, "change": { "do": "remove" } }),
    );
    assert_eq!(shelf.keep(&mut desk).kept, 0);
    act(
        &mut desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": 0, "text": "" }),
    );
    for key in ["Title", "Keywords"] {
        act(
            &mut desk,
            json!({ "on": "file", "do": "about", "key": key, "value": "" }),
        );
    }
    shelf.keep(&mut desk);
    assert!(!has(&unpacked(&shelf.file), "Zebra42"));
}

#[test]
fn one_s_own_new_comment_goes_without_a_whole_save() {
    let start = pages(&["One"]);
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    act(&mut desk, note("Zebra42"));
    shelf.keep(&mut desk);
    remove_first_comment(&mut desk);
    assert_eq!(shelf.keep(&mut desk).kept, start.len());
    assert!(!has(&unpacked(&shelf.file), "Zebra42"));
}

#[test]
fn a_password_leaves_no_readable_start() {
    let start = pages(&["Zebra42 stays secret"]);
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    act(
        &mut desk,
        json!({ "on": "file", "do": "protect", "open": "invented", "change": null, "print": "high", "allow": "most", "copy": true }),
    );
    assert_eq!(shelf.keep(&mut desk).kept, 0);
    act(&mut desk, note("Mango17"));
    assert_eq!(shelf.keep(&mut desk).kept, 0);
    let all = unpacked(&shelf.file);
    assert!(!has(&all, "Zebra42") && !has(&all, "Mango17"));
    let mut held = Desk::open("lease.pdf", shelf.file, Some("invented"), "Ada").unwrap();
    assert_eq!(found(&mut held, 0, "Zebra42").len(), 1);
}

#[test]
fn a_change_taken_back_after_a_whole_save_is_saved_whole() {
    let start = pages(&["One", "Two"]);
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    act(
        &mut desk,
        json!({ "on": "sheet", "do": "remove", "pages": [1] }),
    );
    shelf.keep(&mut desk);
    desk.undo().unwrap();
    assert_eq!(shelf.keep(&mut desk).kept, 0);
    act(&mut desk, note("On"));
    assert_ne!(shelf.keep(&mut desk).kept, 0);
    assert!(shelf.file == desk.save().unwrap());
    assert_eq!(all(&crate::made::desk(shelf.file), "pages").len(), 2);
}

#[test]
fn a_save_whose_answer_was_lost_is_known_again() {
    let start = pages(&["One"]);
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    act(&mut desk, note("Only once"));
    shelf.write(&desk.send(false).unwrap());
    act(&mut desk, note("After it"));
    desk.send(false).unwrap();

    desk.merge(shelf.file.clone()).unwrap();
    shelf.keep(&mut desk);

    let texts: Vec<_> = all(&crate::made::desk(shelf.file), "comments")
        .iter()
        .map(|one| one["text"].clone())
        .collect();
    assert_eq!(texts, ["Only once", "After it"]);
}

#[test]
fn a_change_taken_back_after_a_lost_answer_is_gone_and_a_lost_password_holds() {
    let start = pages(&["Zebra42"]);
    let (mut desk, mut shelf) = (desk(start.clone()), Shelf::new(&start));
    act(&mut desk, note("Not wanted"));
    shelf.write(&desk.send(false).unwrap());
    desk.undo().unwrap();
    desk.merge(shelf.file.clone()).unwrap();
    shelf.keep(&mut desk);
    assert!(all(&crate::made::desk(shelf.file.clone()), "comments").is_empty());

    act(
        &mut desk,
        json!({ "on": "file", "do": "protect", "open": "invented", "change": null, "print": "high", "allow": "most", "copy": true }),
    );
    shelf.write(&desk.send(false).unwrap());
    act(&mut desk, note("Later"));
    desk.merge(shelf.file.clone()).unwrap();
    shelf.keep(&mut desk);
    assert!(!has(&unpacked(&shelf.file), "Zebra42"));
    let held = Desk::open("lease.pdf", shelf.file, Some("invented"), "Ada").unwrap();
    assert_eq!(all(&held, "comments").len(), 1);
}

#[test]
fn what_two_people_change_is_kept_by_ends_too() {
    let start = pages(&["One", "Two"]);
    let (mut ada, mut ben) = (desk(start.clone()), desk(start.clone()));
    let mut shelf = Shelf::new(&start);
    act(&mut ada, note("From Ada"));
    act(&mut ben, note("From Ben"));
    let late = ben.send(false).unwrap();
    shelf.keep(&mut ada);

    ben.merge(shelf.file.clone()).unwrap();
    assert!(!late.bytes.is_empty());
    let sent = shelf.keep(&mut ben);

    assert_ne!(sent.kept, 0);
    assert!(shelf.file == ben.save().unwrap());
    assert_eq!(all(&crate::made::desk(shelf.file), "comments").len(), 2);
}

#[test]
fn a_signed_file_says_that_what_was_removed_stays_inside() {
    let mut first = desk(crate::fidelity::signed());
    act(&mut first, note("Zebra42"));
    let mut desk = desk(first.save().unwrap());
    let index = all(&desk, "comments")[0]["index"].clone();
    let answer = act(
        &mut desk,
        json!({ "on": "comment", "do": "remove", "page": 0, "index": index }),
    );
    assert_eq!(answer["notices"][0]["kind"], "stays");
}
