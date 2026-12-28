use acloud::serde_json::json;

use super::{forwarding, from_text, split, text};
use crate::mailbox::{Contact, Head, Letter};

fn letter(plain: &str) -> Letter {
    let lena = Contact {
        name: "Lena Park".to_owned(),
        address: "lena@example.com".to_owned(),
    };
    Letter {
        way_out: None,
        mail_out: None,
        leaves_at_once: false,
        proof: None,
        head: Head {
            id: "7".to_owned(),
            talk: "3".to_owned(),
            subject: "Boat <keys>".to_owned(),
            sender: lena.name.clone(),
            address: lena.address.clone(),
            recipients: String::new(),
            copies: String::new(),
            at: acloud::Timestamp::now(),
            preview: String::new(),
            read: true,
            starred: false,
            draft: false,
            handed: false,
            files: false,
            enclosed: Vec::new(),
            way_out: String::new(),
            size: 0,
            labels: Vec::new(),
            folders: Vec::new(),
        },
        from: lena.clone(),
        to: vec![lena],
        cc: Vec::new(),
        bcc: Vec::new(),
        reply_to: Vec::new(),
        message_id: None,
        text: plain.to_owned(),
        parts: Vec::new(),
    }
}

#[test]
fn quoted_text_is_split_from_the_answer() {
    let (own, quote) = split("Yes.\n\nOn Monday, Lena wrote:\n> Shall we?\n> Please.");
    assert_eq!(own.trim(), "Yes.");
    assert!(quote.contains("Shall we?"));
    let (own, quote) = split("Nothing quoted here > at all");
    assert_eq!((own, quote), ("Nothing quoted here > at all", ""));
}

#[test]
fn links_open_and_dangerous_ones_do_not() {
    let doc = from_text("See https://example.com/a?b=1&c=2, or javascript:alert(1)").to_string();
    assert!(doc.contains(r#""href":"https://example.com/a?b=1&c=2""#));
    assert!(!doc.contains(r#""href":"javascript"#));
}

#[test]
fn a_formatted_text_has_a_plain_version() {
    let item = |words: &str| {
        json!({"type": "paragraph", "attrs": {"list": {"kind": "ordered", "level": 0}},
            "content": [{"type": "text", "text": words}]})
    };
    let link = json!([{"type": "link", "attrs": {"href": "https://example.com/plan"}}]);
    let doc = json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": "The plan", "marks": link}]},
        item("one"),
        item("two"),
    ]});
    assert_eq!(
        text(&doc),
        "The plan <https://example.com/plan>\n\n1. one\n2. two"
    );
}

#[test]
fn a_forwarded_message_says_what_it_was_about() {
    let names = ["Subject", "To", "Cc"];
    let whole = forwarding(
        &from_text("Look"),
        &letter("Hello"),
        "Forwarded message",
        names,
    );
    assert_eq!(
        text(&whole),
        "Look\n\n---------- Forwarded message ----------\nSubject: Boat <keys>\nTo: Lena Park <lena@example.com>"
    );
}

#[test]
fn the_quote_of_the_cloud_is_split_too() {
    let words = "Me too!\n\nLena Park <lena@example.com>, 2026-12-22 10:00 UTC:\n> Shall we?";
    assert_eq!(split(words).0, "Me too!");
    let flat = "Me too! Lena Park <lena@example.com>, 2026-12-22 10:00 UTC: > Shall we?";
    assert_eq!(super::lead(flat), "Me too!");
}

#[test]
fn the_first_words_end_before_what_was_quoted() {
    let preview = "Me too! Mia On Tue, 22 Dec 2026, Tom <tom@example.net> wrote: > Yes";
    assert_eq!(super::lead(preview), "Me too! Mia");
    assert_eq!(super::lead("On time"), "On time");
    let only = "On Tue, 22 Dec 2026, Tom wrote: > Yes";
    assert_eq!(super::lead(only), only);
}
