use super::*;

fn slice<'a>(raw: &'a [u8], part: &Part) -> &'a str {
    std::str::from_utf8(&raw[part.body as usize..part.end as usize]).unwrap()
}

const MIXED: &str = "From: Lena Vogt <lena@example.com>\r\nTo: \"Berg, Ada\" <ada@example.org>, ben@example.org\r\n\
Subject: =?utf-8?q?Gr=C3=BC=C3=9Fe?= from the\r\n lake\r\nMessage-ID: <One@example.com>\r\n\
References: <a@x> <b@x>\r\nDate: Tue, 22 Dec 2026 10:00:00 +0100\r\n\
Content-Type: multipart/mixed; boundary=\"out\"\r\n\r\npreamble\r\n--out\r\n\
Content-Type: multipart/alternative; boundary=in\r\n\r\n--in\r\nContent-Type: text/plain; charset=iso-8859-1\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\r\nSch=F6n\r\n--in\r\nContent-Type: text/html\r\n\r\n<p>Sch\u{f6}n</p>\r\n--in--\r\n\
\r\n--out\r\nContent-Type: application/pdf; name=\"../../map.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\
Content-Disposition: attachment\r\n\r\nSGVs\r\nbG8=\r\n--out--\r\nepilogue\r\n";

#[test]
fn a_mail_is_taken_apart_without_losing_its_place() {
    let raw = MIXED.as_bytes();
    let root = scan(raw).unwrap();
    let envelope = root.envelope.clone().unwrap();
    assert_eq!(envelope.subject, "Grüße from the lake");
    assert_eq!(envelope.to[0].name, "Berg, Ada");
    assert_eq!(envelope.to[1].address, "ben@example.org");
    assert_eq!(envelope.id.as_deref(), Some("One@example.com"));
    assert_eq!(envelope.references, ["a@x", "b@x"]);
    assert_eq!(envelope.at, Some(1_797_930_000));

    let found = bodies(&root);
    assert_eq!(
        text_of(found.plain[0], slice(raw, found.plain[0]).as_bytes()),
        "Schön"
    );
    assert_eq!(slice(raw, found.html[0]), "<p>Schön</p>");
    assert_eq!(found.files.len(), 1);
    assert_eq!(file_name(0, found.files[0]), "map.pdf");
    let mut decoder = Decoder::new(found.files[0]);
    let mut bytes = Vec::new();
    for some in slice(raw, found.files[0]).as_bytes().chunks(3) {
        bytes.extend(decoder.feed(some));
    }
    bytes.extend(decoder.finish());
    assert_eq!(bytes, b"Hello");
}

#[test]
fn a_forwarded_mail_keeps_its_own_head() {
    let raw = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: message/rfc822\n\n\
Subject: Inner\nFrom: mia@example.com\n\nHello\nthere\n--b--\n";
    let root = scan(raw.as_bytes()).unwrap();
    let forwarded = &root.parts[0];
    assert_eq!(forwarded.kind, "message/rfc822");
    let inner = &forwarded.parts[0];
    assert_eq!(inner.envelope.as_ref().unwrap().subject, "Inner");
    assert_eq!(slice(raw.as_bytes(), inner), "Hello\nthere");
    assert_eq!(inner.lines, 2);
    assert_eq!(file_name(0, forwarded), "attachment-1.eml");
}

#[test]
fn a_mail_without_a_body_or_a_blank_line_is_read() {
    let empty = scan(&b"Subject: Only a head\r\n"[..]).unwrap();
    assert_eq!(empty.envelope.as_ref().unwrap().subject, "Only a head");
    assert_eq!(empty.size(), 0);
    let raw = b"Subject: Hi\r\nThis is no field\r\n";
    let bare = scan(&raw[..]).unwrap();
    assert_eq!(slice(raw, &bare), "This is no field\r\n");
    assert_eq!(scan(&b""[..]).unwrap().size(), 0);
}

#[test]
fn a_hostile_mail_stays_small() {
    let mut deep = String::new();
    for level in 0..200 {
        deep.push_str(&format!(
            "Content-Type: multipart/mixed; boundary=b{level}\n\n--b{level}\n"
        ));
    }
    let root = scan(deep.as_bytes()).unwrap();
    let mut depth = 0;
    let mut part = &root;
    while let Some(inner) = part.parts.first() {
        depth += 1;
        part = inner;
    }
    assert_eq!(depth, MOST_DEPTH);

    let many = format!(
        "Content-Type: multipart/mixed; boundary=b\n\n{}",
        "--b\nContent-Type: text/plain; name=x\n\nx\n".repeat(20_000)
    );
    let root = scan(many.as_bytes()).unwrap();
    assert!(root.is_cut);
    assert!(root.parts.len() <= MOST_PARTS);

    let people = format!("To: {}\nSubject: x\n\nHi", "a@example.com, ".repeat(16_000));
    let root = scan(people.as_bytes()).unwrap();
    let size = acloud::serde_json::to_string(&root).unwrap().len();
    assert!(size < 100_000, "{size}");
}

#[test]
fn no_cut_of_a_mail_breaks_the_reader() {
    for end in 0..MIXED.len() {
        let raw = &MIXED.as_bytes()[..end];
        let root = scan(raw).unwrap();
        let found = bodies(&root);
        for part in found.plain.iter().chain(&found.html).chain(&found.files) {
            assert!(part.body <= part.end && part.end <= end as u64);
        }
    }
}

#[test]
fn packed_bytes_come_back_however_they_are_cut() {
    let part = Part {
        encoding: "base64".to_owned(),
        ..Part::default()
    };
    let packed = b"SGFsbG8g\r\nSGFm ZW4h\r\nQW\r\nJj\r\nZA==\r\n";
    for size in 1..packed.len() {
        let mut decoder = Decoder::new(&part);
        let mut out: Vec<u8> = packed
            .chunks(size)
            .flat_map(|some| decoder.feed(some))
            .collect();
        out.extend(decoder.finish());
        assert_eq!(out, b"Hallo Hafen!Abcd", "{size}");
    }
}
