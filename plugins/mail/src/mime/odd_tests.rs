use super::{bodies, file_name, scan, text_of};

fn read(raw: &[u8]) -> (String, String) {
    let root = scan(raw).unwrap();
    let envelope = root.envelope.clone().unwrap();
    let mut text = String::new();
    for part in bodies(&root).plain {
        text.push_str(&text_of(part, &raw[part.body as usize..part.end as usize]));
    }
    let sender = envelope.from.first().cloned().unwrap_or_default();
    (
        format!("{}|{}|{}", sender.name, sender.address, envelope.subject),
        text,
    )
}

fn body(kind: &str, words: &[u8]) -> String {
    let mut raw = format!("Subject: x\r\nContent-Type: {kind}\r\n\r\n").into_bytes();
    raw.extend(words);
    read(&raw).1
}

const KOELN: &[u8] = b"Gr\xfc\xdfe, 5 \x80";
const PORT: &[u8] = b"\xcf\xf0\xe8\xe2\xe5\xf2";

#[test]
fn a_wrong_or_missing_name_of_the_letters_is_seen_through() {
    let german = "Gr\u{fc}\u{df}e, 5 \u{20ac}";
    for kind in [
        "text/plain",
        "text/plain; charset=utf-8",
        "text/plain; charset=us-ascii",
        "text/plain; charset=iso-8859-1",
        "text/plain; charset=x-unknown",
    ] {
        assert_eq!(body(kind, KOELN), german, "{kind}");
        assert_eq!(body(kind, german.as_bytes()), german, "{kind}");
    }
    let broken = "Gr\u{fc}\u{df}e und \u{df}\u{f6}";
    let mut raw = broken.as_bytes().to_vec();
    raw.push(0xff);
    assert_eq!(body("text/plain", &raw), format!("{broken}\u{fffd}"));
    let japanese = b"\x1b$B$3$s$K$A$O\x1b(B";
    let hello = "\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}";
    assert_eq!(body("text/plain; charset=iso-2022-jp", japanese), hello);
    let seven = b"Gr+APwA3w-e";
    assert_eq!(body("text/plain; charset=utf-7", seven), "Gr\u{fc}\u{df}e");
    assert_eq!(body("text/plain; charset=utf-16", b"Hello"), "Hello");
    let mut html = b"<meta http-equiv=x content='text/html; charset=windows-1251'>".to_vec();
    html.extend(PORT);
    let russian = "\u{41f}\u{440}\u{438}\u{432}\u{435}\u{442}";
    assert!(body("text/html", &html).ends_with(russian));
}

#[test]
fn odd_heads_still_name_sender_and_subject() {
    let wanted = "J\u{f6}rg|joerg@example.net|Gr\u{fc}\u{df}e";
    let latin = b"From: J\xf6rg <joerg@example.net>\nSubject: Gr\xfc\xdfe\n\nHi";
    assert_eq!(read(latin), (wanted.to_owned(), "Hi".to_owned()));
    let spaced = "From : J\u{f6}rg <joerg@example.net>\nSubject  : Gr\u{fc}\u{df}e\n\nHi";
    assert_eq!(
        read(spaced.as_bytes()),
        (wanted.to_owned(), "Hi".to_owned())
    );
    let stored =
        format!("Received: from x\nFrom joerg@example.net Fri Dec 25 10:00:00 2026\n{spaced}");
    assert_eq!(
        read(stored.as_bytes()),
        (wanted.to_owned(), "Hi".to_owned())
    );
    let bent = "see \u{202e}gnp.exe";
    assert_eq!(body("text/plain", bent.as_bytes()), "see gnp.exe");
    let turned = "Subject: bill \u{202e}fdp.exe\n\nHi";
    assert_eq!(read(turned.as_bytes()).0, "||bill fdp.exe");
}

#[test]
fn a_mail_in_parts_without_its_parts_shows_what_is_there() {
    let parts = "--b\nContent-Type: text/plain\n\nThe words\n--b--\n";
    assert_eq!(body("multipart/mixed", parts.as_bytes()), "The words");
    let given = "multipart/mixed; boundary=b";
    assert_eq!(body(given, b"Only words"), "Only words");
    assert_eq!(body(given, b"--b--\n"), "");
    assert_eq!(body("multipart/mixed", b"Only words"), "Only words");
}

#[test]
fn flowing_lines_become_whole_ones() {
    let words = b"One long \r\nline.\r\n\r\n> said \r\n> so\r\n-- \r\nLena";
    let kind = "text/plain; format=flowed";
    assert_eq!(body(kind, words), "One long line.\n\n> said so\n-- \nLena");
    let cut = b"para \r\ngraph\r\n";
    assert_eq!(
        body("text/plain; format=flowed; delsp=yes", cut),
        "paragraph\n"
    );
}

#[test]
fn a_mail_in_a_mail_is_named_by_what_it_is_about() {
    let raw = "Content-Type: multipart/mixed; boundary=b\n\n--b\nContent-Type: message/rfc822\n\n\
        Subject: Re: Boat/Quay\n\nHi\n--b\nContent-Type: message/rfc822\n\nFrom: a@example.net\n\nHi\n\
        --b\nContent-Type: image/gif; name=\"a\u{202e}fig.exe\"\n\nx\n--b--\n";
    let root = scan(raw.as_bytes()).unwrap();
    let files = bodies(&root).files;
    let names: Vec<String> = files
        .iter()
        .enumerate()
        .map(|(n, part)| file_name(n, part))
        .collect();
    assert_eq!(names, ["Re  Boat Quay.eml", "attachment-2.eml", "afig.exe"]);
}
