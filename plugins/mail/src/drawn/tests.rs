use std::time::Instant;

use acloud::blobs;
use acloud::prelude::*;
use acloud::serde_json::Value;
use acloud::testing::TestApp;

use super::{ROOM, draw, text_of};
use crate::mime::scan;

fn mail(kind: &str, body: &str) -> Vec<u8> {
    format!("From: a@example.org\r\nSubject: s\r\nContent-Type: {kind}\r\n\r\n{body}").into_bytes()
}

fn html(body: &str) -> Vec<u8> {
    mail("text/html; charset=utf-8", body)
}

struct Seen {
    blocks: String,
    pictures: Vec<usize>,
    hidden: usize,
    is_cut: bool,
}

fn seen(raw: &[u8]) -> Seen {
    let work = || {
        let blob = blobs::store("message.eml", "message/rfc822", raw)?;
        let shape = scan(&mut &raw[..]).map_err(Error::internal)?;
        let drawn = draw(&blob, &shape, ROOM, super::LONGEST_HTML)?;
        text_of(&blob, &shape, 1000)?;
        Ok(Seen {
            blocks: Value::Array(drawn.blocks).to_string(),
            pictures: drawn.pictures,
            hidden: drawn.hidden,
            is_cut: drawn.is_cut,
        })
    };
    TestApp::start(env!("CARGO_MANIFEST_DIR"))
        .unwrap()
        .run(work)
        .unwrap()
}

#[test]
fn nothing_that_runs_or_reaches_out_is_left() {
    let hostile = r#"<script>steal()</script><style>body{position:fixed}</style>
        <p onclick="steal()" style="position:fixed;top:0">Hello</p>
        <a href="JaVaScRiPt:steal()">two</a> <a href="data:text/html,<script>x</script>">three</a>
        <a href="file:///etc">four</a> <a href="https://example.org/x">six</a>
        <iframe src="https://evil.example"></iframe><form action="https://evil.example"></form>
        <svg onload="steal()"><a href="javascript:x">s</a></svg>
        <meta http-equiv="refresh" content="0;url=https://evil.example">"#;
    let blocks = seen(&html(hostile)).blocks;
    for gone in [
        "steal", "script", "data:", "file:", "position", "onclick", "onload", "evil",
    ] {
        assert!(!blocks.to_lowercase().contains(gone), "{gone}: {blocks}");
    }
    assert!(blocks.contains("Hello") && blocks.contains("https://example.org/x"));
}

#[test]
fn pictures_of_the_web_are_counted_and_never_named() {
    let found = seen(&html(
        r#"<img src="https://cdn.example/banner.png" alt="Banner" width="600" height="90">
        <img src="https://track.example/open.gif?u=1" width="1" height="1">"#,
    ));
    assert_eq!(found.hidden, 1);
    assert!(!found.blocks.contains(".example/"), "{}", found.blocks);
}

#[test]
fn a_newsletter_keeps_its_place_its_sizes_and_its_buttons() {
    let page = r##"<table width="100%"><tr><td align="center"><table width="640">
        <tr><td style="padding:24px 80px;font-size:28px">Captains</td></tr>
        <tr><td><a href="https://example.org/a" style="background:#e67e22;text-decoration:none">Read</a></td></tr>
        </table></td></tr></table>"##;
    let blocks = seen(&html(page)).blocks;
    for kept in [
        r#""align":"center","kind":"table""#,
        r#""padding":[24,40,24,40]"#,
        r#""size":28"#,
        r#""bare":true"#,
    ] {
        assert!(blocks.contains(kept), "{kept}: {blocks}");
    }
}

#[test]
fn a_text_from_the_right_says_so() {
    let page = r#"<div dir="rtl"><p>one</p><ul><li>two</li></ul></div><p>three</p>"#;
    let blocks = seen(&html(page)).blocks;
    assert_eq!(blocks.matches(r#""rtl":true"#).count(), 2, "{blocks}");
}

#[test]
fn letters_too_small_to_read_never_reach_the_page() {
    let blocks = seen(&html(
        r#"<p>Pay <span style="font-size:1px">nobody sees this</span> today.</p>
        <p style="font-size:0">nor this</p><p style="font-size:4px">small print</p>"#,
    ))
    .blocks;
    for gone in ["nobody", "nor this", r#""size":1,"#, r#""size":4,"#] {
        assert!(!blocks.contains(gone), "{gone}: {blocks}");
    }
    assert!(blocks.contains("today") && blocks.contains("small print"));
}

#[test]
fn a_picture_of_the_mail_is_found_among_its_files() {
    let raw = mail(
        "multipart/related; boundary=b",
        "--b\r\nContent-Type: text/html\r\n\r\n<img src=\"cid:logo@x\"><img src=\"cid:none\" alt=\"gone\">\r\n--b\r\nContent-Type: image/png\r\nContent-ID: <logo@x>\r\nContent-Transfer-Encoding: base64\r\n\r\niVBORw0KGgo=\r\n--b--\r\n",
    );
    let found = seen(&raw);
    assert_eq!(found.pictures, [0]);
    assert!(found.blocks.contains("gone"));
}

#[test]
fn huge_and_deep_mails_stay_small() {
    let deep = format!(
        "{}core{}",
        "<table><tr><td>".repeat(1000),
        "</td></tr></table>".repeat(1000)
    );
    let found = seen(&html(&deep));
    assert!(found.blocks.contains("core"));
    for huge in ["<p>abcdefghij</p>".repeat(600_000), "a".repeat(10 << 20)] {
        let started = Instant::now();
        let found = seen(&html(&huge));
        assert!(found.is_cut && found.blocks.len() < ROOM * 2);
        assert!(started.elapsed().as_secs() < 30);
    }
}

#[test]
fn broken_letters_and_plain_words_still_read() {
    let mut raw = mail("text/html; charset=x-no-such", "<p>");
    raw.extend_from_slice(b"ok \xff\xfe\xc3 <div><table><td><<<a href='");
    seen(&raw);
    let plain = seen(&mail(
        "text/plain",
        "See https://example.org/a\r\n\r\n> earlier\r\n",
    ));
    assert!(plain.blocks.contains("\"quote\":1"), "{}", plain.blocks);
    assert!(plain.blocks.contains("\"link\":\"https://example.org/a\""));
}

#[test]
fn an_endless_line_and_an_empty_page_beside_words_still_read() {
    let long = seen(&mail("text/plain", &"boat ".repeat(200_000)));
    assert!(long.is_cut && long.blocks.contains("boat boat"));
    let both = |page: &str| {
        let parts = format!(
            "--b\r\nContent-Type: text/plain\r\n\r\nThe words\r\n--b\r\nContent-Type: text/html\r\n\r\n{page}\r\n--b--\r\n"
        );
        seen(&mail("multipart/alternative; boundary=b", &parts)).blocks
    };
    assert!(both("<html><body> <br></body></html>").contains("The words"));
    assert!(!both("<p>The page</p>").contains("The words"));
}

#[test]
fn a_mail_reads_no_more_than_it_is_given() {
    let raw = html(&"<p>A <b>very</b> long report.</p>".repeat(20_000));
    let work = || {
        let blob = blobs::store("message.eml", "message/rfc822", &raw)?;
        let shape = scan(&mut &raw[..]).map_err(Error::internal)?;
        draw(&blob, &shape, ROOM, 40_000)
    };
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).unwrap();
    let drawn = app.run(work).unwrap();
    assert!(drawn.is_cut && !drawn.blocks.is_empty());
    assert!(drawn.read <= 40_000);
}
