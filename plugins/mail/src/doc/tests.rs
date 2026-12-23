use acloud::serde_json::json;

use super::{forwarded, from_text, html, quoted, split, text};
use crate::mailbox::{Contact, Head, Letter};

fn letter(plain: &str, html: Option<&str>) -> Letter {
    let lena = Contact {
        name: "Lena Park".to_owned(),
        address: "lena@example.com".to_owned(),
    };
    Letter {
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
            files: false,
            size: 0,
            labels: Vec::new(),
            folders: Vec::new(),
        },
        from: lena,
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        reply_to: Vec::new(),
        message_id: None,
        text: plain.to_owned(),
        html: html.map(str::to_owned),
        parts: Vec::new(),
        cut: false,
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
fn formatting_becomes_plain_mail_html() {
    let doc = json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [
            {"type": "text", "text": "Hi <you>", "marks": [{"type": "bold"}]},
            {"type": "text", "text": " there", "marks": [{"type": "link", "attrs": {"href": "javascript:x"}}]},
        ]},
        {"type": "paragraph", "attrs": {"list": {"kind": "bullet", "level": 0}}, "content": [{"type": "text", "text": "one"}]},
    ]});
    let made = html(&doc);
    assert!(made.contains("<b>Hi &lt;you&gt;</b> there"));
    assert!(made.contains("<ul><li>one</li></ul>"));
    assert!(!made.contains("javascript"));
    assert!(text(&doc).contains("Hi <you> there"));
}

#[test]
fn an_answer_quotes_without_scripts() {
    let html =
        "<html><head><title>x</title></head><body><p>Hello</p><script>bad()</script></body></html>";
    let (plain, rich) = quoted(
        &letter("Hello\n> older", Some(html)),
        "On Monday, Lena wrote:",
    );
    assert_eq!(plain, "On Monday, Lena wrote:\n> Hello\n>> older");
    assert!(rich.contains("<p>Hello</p>") && !rich.contains("bad()"));
}

#[test]
fn a_forwarded_message_names_its_sender() {
    let names = ["From", "Date", "Subject", "To", "Cc"];
    let (plain, rich) = forwarded(&letter("Hello", None), "Forwarded", names, "Monday");
    assert!(plain.contains("From: Lena Park <lena@example.com>\nDate: Monday"));
    assert!(rich.contains("Subject: Boat &lt;keys&gt;") && !plain.contains("Cc:"));
}

#[test]
fn the_first_words_end_before_what_was_quoted() {
    let preview = "Me too! Mia On Tue, 22 Dec 2026, Tom <tom@example.net> wrote: > Yes";
    assert_eq!(super::lead(preview), "Me too! Mia");
    assert_eq!(super::lead("On time"), "On time");
    let only = "On Tue, 22 Dec 2026, Tom wrote: > Yes";
    assert_eq!(super::lead(only), only);
}
