use acloud::blobs;
use acloud::serde_json::json;
use acloud::testing::TestApp;

use super::*;
use crate::mime::{self, scan};
use crate::store::Content;

fn who(name: &str, address: &str) -> Contact {
    Contact {
        name: name.to_owned(),
        address: address.to_owned(),
    }
}

fn letter() -> Letter {
    Letter {
        from: who("Ada Berg", "ada@example.org"),
        to: vec![
            who("Jürgen \"Jo\" Größe", "jo@example.com"),
            who("", "mia@example.com"),
        ],
        cc: (0..12)
            .map(|n| who("Lena, Vogt", &format!("lena{n}@example.com")))
            .collect(),
        bcc: vec![who("", "ben@example.org")],
        subject:
            "Grüße aus dem Hafen, mit sehr vielen Wörtern bis über das Ende einer Zeile hinaus ⛵"
                .to_owned(),
        text: "Hallo\n.Punkt\nÄpfel = gut \n".to_owned(),
        html: Some("<p>Hallo</p>".to_owned()),
        parent: Some("a@example.com".to_owned()),
        references: vec!["z@example.com".to_owned(), "a@example.com".to_owned()],
        files: Vec::new(),
        message_id: "abc123@example.org".to_owned(),
        date: Timestamp::now(),
        is_automatic: false,
    }
}

fn run<T>(work: impl FnOnce() -> Result<T>) -> T {
    TestApp::start(env!("CARGO_MANIFEST_DIR"))
        .unwrap()
        .run(work)
        .unwrap()
}

#[test]
fn every_word_comes_back_as_it_was_written() {
    let raw = run(|| write(&letter())?.bytes());
    let text = String::from_utf8(raw.clone()).unwrap();
    assert!(text.is_ascii());
    let longest = text.split("\r\n").map(str::len).max().unwrap();
    assert!(longest <= 78, "{longest}");
    assert!(!text.replace("\r\n", "").contains(['\r', '\n']));
    let shape = scan(&mut &raw[..]).unwrap();
    let envelope = shape.envelope.as_deref().unwrap();
    let wanted = letter();
    assert_eq!(envelope.subject, wanted.subject);
    assert_eq!(envelope.to[0].name, wanted.to[0].name);
    assert_eq!((envelope.cc.len(), envelope.bcc.len()), (12, 1));
    assert_eq!(envelope.cc[11].name, "Lena, Vogt");
    assert_eq!(envelope.references, wanted.references);
    let found = mime::bodies(&shape);
    let part = found.plain[0];
    let body = &raw[usize::try_from(part.body).unwrap()..usize::try_from(part.end).unwrap()];
    assert_eq!(mime::text_of(part, body).trim_end(), wanted.text.trim_end());
}

#[test]
fn files_and_pictures_travel_with_the_mail() {
    let picture: Vec<u8> = (0..200_000_u32).map(|n| n.to_le_bytes()[1]).collect();
    let name = "Übersicht der Boote im Sommer, mit allen Plänen und Preisen für die Gäste.png";
    let raw = run(|| {
        let blob = blobs::store(name, "image/png", &picture)?;
        let file = |id: Option<&str>| Enclosed {
            name: name.to_owned(),
            kind: "image/png".to_owned(),
            id: id.map(str::to_owned),
            source: Source::Blob(blob.clone()),
        };
        let files = vec![file(Some("one@x")), file(None)];
        let first = write(&Letter { files, ..letter() })?;
        let shape = scan(&mut first.reader()).map_err(Error::internal)?;
        let again = mime::bodies(&shape)
            .files
            .into_iter()
            .cloned()
            .map(|part| Enclosed {
                name: "again.png".to_owned(),
                kind: part.kind.clone(),
                id: None,
                source: Source::Part {
                    blob: first.id.clone(),
                    part: Box::new(part),
                },
            });
        write(&Letter {
            files: again.collect(),
            ..letter()
        })?
        .bytes()
    });
    let shape = scan(&mut &raw[..]).unwrap();
    let found = mime::bodies(&shape);
    assert_eq!(found.files.len(), 2);
    for part in found.files {
        let body = &raw[usize::try_from(part.body).unwrap()..usize::try_from(part.end).unwrap()];
        let mut decoder = mime::Decoder::new(part);
        let mut bytes = decoder.feed(body);
        bytes.extend(decoder.finish());
        assert!(bytes == picture);
    }
}

#[test]
fn a_file_keeps_its_long_name() {
    let name = "Übersicht der Boote im Sommer, mit allen Plänen und Preisen für die Gäste.pdf";
    let raw = run(|| {
        let file = Enclosed {
            name: name.to_owned(),
            kind: "application/pdf".to_owned(),
            id: None,
            source: Source::Blob(blobs::store(name, "application/pdf", b"%PDF")?),
        };
        write(&Letter {
            files: vec![file],
            html: None,
            ..letter()
        })?
        .bytes()
    });
    let shape = scan(&mut &raw[..]).unwrap();
    assert_eq!(mime::file_name(0, mime::bodies(&shape).files[0]), name);
}

#[test]
fn nobody_writes_a_head_of_their_own() {
    let bad = "Boat\r\nBcc: eve@example.com\r\n\r\nBody";
    let raw = run(|| {
        write(&Letter {
            subject: bad.to_owned(),
            to: vec![who(bad, "jo@example.com")],
            bcc: Vec::new(),
            ..letter()
        })?
        .bytes()
    });
    let shape = scan(&mut &raw[..]).unwrap();
    assert!(shape.envelope.unwrap().bcc.is_empty());
}

#[test]
fn a_text_becomes_clean_html() {
    let document = json!({"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": "<script>x</script> "},
            {"type": "text", "text": "site", "marks": [{"type": "link", "attrs": {"href": "https://example.org"}}, {"type": "bold"}]}]},
        {"type": "paragraph", "content": [{"type": "text", "text": "bad", "marks": [{"type": "link", "attrs": {"href": "javascript:x"}},
            {"type": "textStyle", "attrs": {"color": "red;position:fixed"}}]}]},
        {"type": "paragraph", "attrs": {"list": {"kind": "bullet", "level": 0}}, "content": [{"type": "text", "text": "first"}]},
        {"type": "paragraph", "attrs": {"list": {"kind": "bullet", "level": 1}}, "content": [{"type": "text", "text": "inner"}]},
        {"type": "paragraph", "content": [{"type": "image", "attrs": {"src": "https://track.example/p.gif"}}]}]});
    let html = html_of(&document).unwrap();
    assert!(html.contains("&lt;script&gt;"), "{html}");
    assert!(html.contains("<a href=\"https://example.org\"><b>site</b></a>"));
    assert!(html.contains("<ul><li>first</li><ul><li>inner</li></ul></ul>"));
    for gone in ["javascript", "position", "track.example"] {
        assert!(!html.contains(gone), "{gone}: {html}");
    }
    let mut deep = json!("x");
    for _ in 0..60 {
        deep = json!({"type": "panel", "content": [deep]});
    }
    assert!(html_of(&json!({"type": "doc", "content": [deep]})).is_err());
}

#[test]
fn a_quote_keeps_the_words_and_drops_the_scripts() {
    let raw = b"From: Ada <ada@example.org>\r\nDate: Wed, 23 Dec 2026 10:00:00 +0000\r\nContent-Type: text/html\r\n\r\n<p onclick=x()>Original words</p><script>steal()</script>";
    let found = run(|| {
        let blob = blobs::store("message.eml", "message/rfc822", raw)?;
        quote(&Content {
            id: 1,
            blob: blob.id,
            shape: scan(&mut &raw[..]).map_err(Error::internal)?,
            proof: None,
        })
    });
    assert!(
        found
            .text
            .contains("Ada <ada@example.org>, 2026-12-23 10:00 UTC:\n> Original words"),
        "{}",
        found.text
    );
    assert!(found.html.contains("<blockquote>") && found.html.contains("Original words"));
    assert!(!found.html.contains("steal") && !found.html.contains("onclick"));
}
