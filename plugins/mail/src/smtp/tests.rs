use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use crate::wire::script::{Script, finish};

#[derive(Clone, Default)]
struct Office(Rc<RefCell<Vec<Handed>>>);

impl Desk<String> for Office {
    async fn may_send_as(&self, person: &String, address: &str) -> Result<bool> {
        Ok(person == address)
    }

    async fn reach(&self, address: &str) -> Result<Reach> {
        Ok(match address.split_once('@') {
            Some(("ada" | "ben", "example.org")) => Reach::Here,
            Some((_, "example.org")) => Reach::Unknown,
            _ => Reach::Elsewhere,
        })
    }

    async fn piece(&self, bytes: Vec<u8>) -> Result<String> {
        Ok(format!("{} bytes", bytes.len()))
    }

    async fn prove(&self, claim: &Claim<'_>, seen: &Seen) -> Proof {
        Proof {
            from: seen.from.clone().unwrap_or_default(),
            mailed: format!("{} {} {:?}", claim.sender, claim.helo, claim.ip),
            ..Proof::default()
        }
    }

    async fn take(&self, _: Option<&String>, mail: Handed) -> Result<Reply> {
        self.0.borrow_mut().push(mail);
        Ok(Reply::new(250, "2.0.0 Message accepted"))
    }
}

struct Talk {
    codes: Vec<String>,
    mails: Vec<Handed>,
}

fn talk(role: Role, is_secure: bool, input: &[&[u8]]) -> Talk {
    let wire = Script::new(input, is_secure);
    let office = Office::default();
    let setup = Setup {
        host: "mail.example.org".to_owned(),
        role,
        can_secure: true,
    };
    finish(Session::new(wire.clone(), office.clone(), setup).run()).unwrap();
    let codes = wire
        .said()
        .lines()
        .filter(|line| line.as_bytes().get(3) == Some(&b' '))
        .map(|line| line[..3].to_owned())
        .collect();
    let mails = office.0.take();
    Talk { codes, mails }
}

fn receive(input: &str) -> Talk {
    talk(Role::Receiving, false, &[input.as_bytes()])
}

const POSTFIX: &str = "EHLO mail.example.com\r\n\
MAIL FROM:<lena@example.com> SIZE=342 BODY=8BITMIME\r\nRCPT TO:<ada@example.org>\r\nDATA\r\n\
Received: by mail.example.com (Postfix, from userid 1000)\r\n\tid 4F1; Tue, 22 Dec 2026 10:00:00 +0100 (CET)\r\n\
From: Lena <lena@example.com>\r\nSubject: Boat\r\n\r\nWe leave.\r\n..hidden dot\r\n.\r\nQUIT\r\n";

#[test]
fn postfix_hands_over_a_mail_in_one_go() {
    let found = receive(POSTFIX);
    assert_eq!(
        found.codes,
        ["220", "250", "250", "250", "354", "250", "221"]
    );
    let mail = &found.mails[0];
    assert_eq!(
        (mail.from.as_str(), &mail.to[..]),
        ("lena@example.com", &["ada@example.org".to_owned()][..])
    );
    let text = String::from_utf8_lossy(&mail.last);
    assert!(text.ends_with("We leave.\r\n.hidden dot\r\n"), "{text}");
    assert_eq!(mail.helo, "mail.example.com");
}

#[test]
fn every_way_to_cut_the_bytes_gives_the_same_mail() {
    let whole = receive(POSTFIX).mails;
    let bytes = POSTFIX.as_bytes();
    let single: Vec<&[u8]> = bytes.chunks(1).collect();
    assert_eq!(talk(Role::Receiving, false, &single).mails, whole);
    for at in 1..bytes.len() {
        let (one, two) = bytes.split_at(at);
        assert_eq!(
            talk(Role::Receiving, false, &[one, two]).mails,
            whole,
            "cut at {at}"
        );
    }
}

#[test]
fn a_large_sender_uses_encryption_and_chunks() {
    let found = talk(
        Role::Receiving,
        false,
        &[
            b"EHLO out.example.net\r\n",
            b"STARTTLS\r\n",
            b"EHLO out.example.net\r\n",
            b"MAIL FROM:<mia@example.net> SIZE=30\r\nRCPT TO:<ada@example.org>\r\nRCPT TO:<ben@example.org>\r\nBDAT 15\r\nSubject: Boat\r\nBDAT 12 LAST\r\n\r\nWe leave\r\n",
            b"QUIT\r\n",
        ],
    );
    assert_eq!(
        found.codes,
        [
            "220", "250", "220", "250", "250", "250", "250", "250", "250", "221"
        ]
    );
    let mail = &found.mails[0];
    assert!(mail.secure);
    assert_eq!(mail.to.len(), 2);
    assert_eq!(mail.last, b"Subject: Boat\r\n\r\nWe leave\r\n");
}

#[test]
fn a_bounce_and_the_postmaster_are_received() {
    let found = receive(
        "HELO x.example.com\r\nMAIL FROM:<>\r\nRCPT TO:<@a.example,@b.example:ada@example.org>\r\nDATA\r\n\r\n.\r\n",
    );
    assert_eq!(found.codes, ["220", "250", "250", "250", "354", "250"]);
    assert_eq!(found.mails[0].from, "");
}

#[test]
fn a_second_mail_cannot_be_smuggled_into_the_first() {
    let start = "EHLO x.example.com\r\nMAIL FROM:<a@example.com>\r\nRCPT TO:<ada@example.org>\r\nDATA\r\nSubject: a\r\n\r\n";
    for end in ["x\n.\r\n", "x\r.\r\n", "x\n.\n", "x\r\n.\n", "x\r\n.\r"] {
        let input = format!("{start}{end}MAIL FROM:<b@example.com>\r\n.\r\n");
        let found = receive(&input);
        assert!(found.mails.is_empty(), "{end:?}");
        assert_eq!(found.codes.last().unwrap(), "554", "{end:?}");
    }
    let found = talk(
        Role::Receiving,
        false,
        &[b"EHLO x.example.com\r\nSTARTTLS\r\nMAIL FROM:<a@example.com>\r\n"],
    );
    assert_eq!(found.codes, ["220", "250", "554"]);
}

#[test]
fn a_stranger_cannot_use_the_server_for_others() {
    let found = receive(
        "MAIL FROM:<a@example.com>\r\nEHLO x.example.com\r\nRCPT TO:<ada@example.org>\r\n\
MAIL FROM:<a@example.com>\r\nDATA\r\nRCPT TO:<x@example.net>\r\nRCPT TO:<nobody@example.org>\r\nRCPT TO:<not an address>\r\n\
AUTH PLAIN AGFkYQBhcHAtd29yZA==\r\n",
    );
    assert_eq!(
        found.codes,
        [
            "220", "503", "250", "503", "250", "554", "554", "550", "501", "502"
        ]
    );
}

#[test]
fn guessing_addresses_ends_the_connection() {
    let guesses: String = (0..9)
        .map(|n| format!("RCPT TO:<g{n}@example.org>\r\n"))
        .collect();
    let found = receive(&format!(
        "EHLO x.example.com\r\nMAIL FROM:<a@example.com>\r\n{guesses}"
    ));
    assert_eq!(found.codes[3..], ["550", "550", "550", "550", "421"]);
}

#[test]
fn nonsense_and_floods_end_by_themselves() {
    assert_eq!(
        receive(&"\u{0}\r\n".repeat(500)).codes.last().unwrap(),
        "421"
    );
    assert_eq!(receive(&"A".repeat(10_000)).codes, ["220", "500"]);
    assert_eq!(
        receive("EHLO x.example.com\nQUIT\r\n").codes,
        ["220", "500"]
    );
    let slow: Vec<&[u8]> = vec![b"A"; 6_000];
    assert_eq!(talk(Role::Receiving, false, &slow).codes, ["220", "500"]);
    let big =
        "EHLO x.example.com\r\nMAIL FROM:<a@example.com> SIZE=99999999\r\nBDAT 999999999999\r\n";
    assert_eq!(receive(big).codes, ["220", "250", "552", "552"]);
}

#[test]
fn a_large_mail_leaves_in_pieces() {
    let line = "0123456789abcdefghijklmnopqrstuvwxyz\r\n".repeat(20_000);
    let found = receive(&format!(
        "EHLO x.example.com\r\nMAIL FROM:<a@example.com>\r\nRCPT TO:<ada@example.org>\r\nDATA\r\n\r\n{line}.\r\n"
    ));
    let mail = &found.mails[0];
    assert_eq!(mail.pieces, ["262144 bytes", "262144 bytes"]);
    assert_eq!(
        mail.pieces.len() * 262_144 + mail.last.len(),
        line.len() + 2
    );
}

#[test]
fn a_mail_program_signs_in_and_sends() {
    let input: &[&[u8]] = &[
        b"EHLO [192.0.2.7]\r\n",
        b"AUTH PLAIN AGFkYUBleGFtcGxlLm9yZwBhcHAtd29yZA==\r\n",
        b"MAIL FROM:<ben@example.org>\r\nMAIL FROM:<ada@example.org>\r\nRCPT TO:<lena@example.com>\r\nDATA\r\n",
        b"Subject: Boat\r\n\r\nYes\r\n.\r\n",
    ];
    let found = talk(Role::Sending, true, input);
    assert_eq!(
        found.codes,
        ["220", "250", "235", "553", "250", "250", "354", "250"]
    );
    assert_eq!(found.mails.len(), 1);
    assert_eq!(
        talk(Role::Sending, false, input).codes[2..4],
        ["538", "530"]
    );
}

#[test]
fn a_wrong_password_is_refused_three_times() {
    let step = "AUTH LOGIN\r\nYWRhQGV4YW1wbGUub3Jn\r\nd3Jvbmc=\r\n";
    let found = talk(
        Role::Sending,
        true,
        &[format!("EHLO x\r\n{}", step.repeat(4)).as_bytes()],
    );
    assert_eq!(
        found.codes[2..],
        [
            "334", "334", "535", "334", "334", "535", "334", "334", "535"
        ]
    );
}
