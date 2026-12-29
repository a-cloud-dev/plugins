use std::cell::RefCell;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Duration;

use acloud::prelude::*;

use super::{Broken, Known, Opened, PIECE, Reader};
use crate::smtp;
use crate::wire::script::{Script, finish};
use crate::wire::{More, Way};

fn uid(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

fn talk(answers: &[&str]) -> (Script, Reader<Script>) {
    let input: Vec<&[u8]> = answers.iter().map(|one| one.as_bytes()).collect();
    let script = Script::new(&input, true);
    (script.clone(), Reader::enter(script))
}

fn listed(answer: &str) -> Result<Vec<Known>, Broken> {
    finish(talk(&[answer]).1.list(uid(5), uid(9)))
}

fn mail_of(answers: &[&str]) -> Result<Vec<u8>, Broken> {
    let mut mail = Vec::new();
    let (_, mut reader) = talk(answers);
    let read = finish(reader.mail(uid(5), async |some| {
        mail.extend_from_slice(&some);
        Ok(())
    }));
    read.map(|size| {
        assert_eq!(size as usize, mail.len());
        mail
    })
}

struct Endless {
    start: Vec<Vec<u8>>,
    then: Vec<u8>,
    given: usize,
}

impl Endless {
    fn new(start: &[&str], then: &str) -> Self {
        let start = start.iter().rev();
        Self {
            start: start.map(|one| one.as_bytes().to_vec()).collect(),
            then: then.repeat(65_536 / then.len()).into_bytes(),
            given: 0,
        }
    }
}

impl Way for Endless {
    async fn more(&mut self, _: Duration) -> Result<More> {
        if let Some(start) = self.start.pop() {
            return Ok(More::Data(start));
        }
        self.given += self.then.len();
        assert!(self.given < 64 * 1024 * 1024, "it reads for ever");
        Ok(More::Data(self.then.clone()))
    }

    async fn send(&mut self, _: &[u8]) -> Result<()> {
        Ok(())
    }
}

fn endless(start: &[&str], then: &str) -> Broken {
    let mut reader = Reader::enter(Endless::new(start, then));
    finish(reader.list(uid(5), uid(9))).unwrap_err()
}

#[test]
fn a_folder_is_opened_listed_and_read() {
    let open = "* 2 EXISTS\r\n* OK [UIDVALIDITY 7] x\r\n* OK [UIDNEXT 10] x\r\nm1 OK done\r\n";
    let list = "* 1 FETCH (UID 5 FLAGS (\\Seen $Work) INTERNALDATE \"01-Feb-2026 10:00:00 +0100\" RFC822.SIZE 4)\r\n\
        * 2 FETCH (UID 9 FLAGS () INTERNALDATE \"01-Feb-2026 10:00:00 +0100\" RFC822.SIZE 6)\r\nm2 OK done\r\n";
    let body = "* 1 FETCH (UID 5 BODY[]<0> {4}\r\nBoat)\r\nm3 OK done\r\n";
    let (script, mut reader) = talk(&[open, list, body]);

    let opened = finish(reader.open("INBOX")).unwrap();
    let known = finish(reader.list(uid(5), uid(9))).unwrap();
    let mut mail = Vec::new();
    let size = finish(reader.mail(uid(5), async |some| {
        mail.extend_from_slice(&some);
        Ok(())
    }));

    let expected = Opened {
        validity: 7,
        next: Some(10),
        count: 2,
    };
    assert_eq!(opened, expected);
    assert_eq!(known[0].flags, ["\\Seen", "$Work"]);
    assert_eq!((known[1].uid, known[1].size), (uid(9), 6));
    assert_eq!(known[1].at.unix_seconds(), 1_769_936_400);
    assert_eq!((size, mail.as_slice()), (Ok(4), &b"Boat"[..]));
    let said = script.said();
    assert!(said.contains("EXAMINE INBOX"), "{said}");
    assert!(
        said.contains("UID FETCH 5:9 (UID FLAGS RFC822.SIZE INTERNALDATE)"),
        "{said}"
    );
    assert!(said.contains("BODY.PEEK[]<0.524288>"), "{said}");
}

#[test]
fn a_refusal_is_told_in_short_and_without_signs_of_control() {
    let long = "no ".repeat(500);
    let answer = format!("m1 NO [NONEXISTENT] {long}\r\n");
    let Err(Broken::Refused(said)) = finish(talk(&[&answer]).1.open("INBOX")) else {
        panic!("not refused");
    };
    assert!(said.starts_with("no no") && said.len() <= 200, "{said}");
}

#[test]
fn a_server_that_says_goodbye_is_left() {
    assert_eq!(listed("* BYE\r\n").unwrap_err(), Broken::Gone);
    assert_eq!(listed("* BYE off\r\n").unwrap_err(), Broken::Gone);
}

#[test]
fn an_answer_to_something_else_ends_nothing() {
    let answer = "m0 OK late\r\nx9 NO other\r\n* 1 FETCH (UID 5 FLAGS () INTERNALDATE \"01-Feb-2026 10:00:00 +0100\" RFC822.SIZE 4)\r\nm1 OK done\r\n";
    assert_eq!(listed(answer).unwrap().len(), 1);
    assert_eq!(listed("m0 OK late\r\n").unwrap_err(), Broken::Gone);
}

#[test]
fn what_was_not_asked_for_is_left_out() {
    let answer = "* 9 EXISTS\r\n* 3 EXPUNGE\r\n* LIST () \"/\" \"Odd\"\r\n* ???\r\n\
        * 1 FETCH (UID 5 FLAGS () INTERNALDATE \"01-Feb-2026 10:00:00 +0100\" RFC822.SIZE 4)\r\n* 2 FETCH (FLAGS (\\Seen))\r\n\
        * 3 FETCH (UID 77 FLAGS () INTERNALDATE \"01-Feb-2026 10:00:00 +0100\" RFC822.SIZE 4)\r\nm1 OK done\r\n";
    let uids: Vec<u32> = listed(answer)
        .unwrap()
        .iter()
        .map(|one| one.uid.get())
        .collect();
    assert_eq!(uids, [5]);
}

#[test]
fn garbage_is_no_answer() {
    assert_eq!(listed("\0\u{1}\u{2}garbage\r\n").unwrap_err(), Broken::Odd);
    assert_eq!(listed("<html>\r\n").unwrap_err(), Broken::Odd);
}

#[test]
fn deep_nesting_ends_without_a_crash() {
    let deep = "(".repeat(400_000);
    for start in [
        "* 1 FETCH (BODYSTRUCTURE ",
        "* 1 FETCH (ENVELOPE ",
        "* THREAD ",
        "* 1 FETCH ",
    ] {
        let answer = format!("{start}{deep}\r\nm1 OK done\r\n");
        assert_eq!(listed(&answer), Ok(Vec::new()), "{start}");
    }
}

#[test]
fn a_line_without_an_end_is_given_up() {
    assert_eq!(endless(&[], "x"), Broken::TooMuch);
    assert_eq!(endless(&["* 1 FETCH (FLAGS ("], "seen "), Broken::TooMuch);
}

#[test]
fn a_length_that_never_comes_is_given_up() {
    let start = "* 1 FETCH (UID 5 BODY[] {4294967295}\r\n";
    assert_eq!(endless(&[start], "x"), Broken::TooMuch);
}

#[test]
fn an_answer_without_an_end_is_given_up() {
    assert_eq!(endless(&[], "* 1 EXISTS\r\n"), Broken::TooMuch);
    assert_eq!(endless(&[], "m0 OK late\r\n"), Broken::TooMuch);
    let line =
        "* 1 FETCH (UID 5 FLAGS () INTERNALDATE \"01-Feb-2026 10:00:00 +0100\" RFC822.SIZE 4)\r\n";
    assert_eq!(endless(&[], line), Broken::TooMuch);
}

fn piece(tag: u32, start: u32, of: u32, size: usize) -> String {
    let body = "x".repeat(size);
    format!("* 1 FETCH (UID {of} BODY[]<{start}> {{{size}}}\r\n{body})\r\nm{tag} OK done\r\n")
}

#[test]
fn a_large_mail_comes_in_pieces() {
    let whole = PIECE as usize;
    let answers = [piece(1, 0, 5, whole), piece(2, PIECE, 5, 10)];
    let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
    assert_eq!(mail_of(&answers).unwrap().len(), whole + 10);
    let nothing = "* 1 FETCH (UID 5 BODY[]<524288> NIL)\r\nm2 OK done\r\n";
    assert_eq!(mail_of(&[answers[0], nothing]).unwrap().len(), whole);
}

#[test]
fn a_mail_without_an_end_is_given_up() {
    let most = smtp::LARGEST / PIECE as usize + 3;
    let answers = (0..most).map(|at| {
        let at = u32::try_from(at).unwrap();
        piece(at + 1, at * PIECE, 5, PIECE as usize)
    });
    let answers: Vec<String> = answers.collect();
    let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
    assert_eq!(mail_of(&answers).unwrap_err(), Broken::TooMuch);
}

#[test]
fn only_the_asked_piece_of_the_asked_mail_is_taken() {
    assert_eq!(mail_of(&[&piece(1, 0, 6, 4)]).unwrap_err(), Broken::Odd);
    assert_eq!(mail_of(&[&piece(1, 9, 5, 4)]).unwrap_err(), Broken::Odd);
    let long = PIECE as usize + 1;
    assert_eq!(
        mail_of(&[&piece(1, 0, 5, long)]).unwrap_err(),
        Broken::TooMuch
    );
    let gone = "* 1 FETCH (UID 5 BODY[]<0> NIL)\r\nm1 OK done\r\n";
    assert_eq!(mail_of(&[gone]).unwrap_err(), Broken::Odd);
    assert_eq!(mail_of(&["m1 OK done\r\n"]).unwrap_err(), Broken::Odd);
    let cut = "* 1 FETCH (UID 5 BODY[]<0> {40}\r\nBoa";
    assert_eq!(mail_of(&[cut]).unwrap_err(), Broken::Gone);
}

#[test]
fn after_a_break_nothing_more_is_asked() {
    let (script, mut reader) = talk(&["garbage\r\n", "m2 OK done\r\n"]);
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Odd));
    let said = script.said();
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Gone));
    assert_eq!(script.said(), said);
}

struct Dripping(Rc<RefCell<Vec<u8>>>);

impl Way for Dripping {
    async fn more(&mut self, _: Duration) -> Result<More> {
        std::thread::sleep(Duration::from_millis(1));
        let mut left = self.0.borrow_mut();
        match left.is_empty() {
            true => Ok(More::Late),
            false => Ok(More::Data(vec![left.remove(0)])),
        }
    }

    async fn send(&mut self, _: &[u8]) -> Result<()> {
        Ok(())
    }
}

#[test]
fn a_server_that_drips_is_given_up() {
    let answers = "* 1 EXISTS\r\n".repeat(4).into_bytes();
    let left = Rc::new(RefCell::new(answers));
    let mut reader = Reader::enter(Dripping(left.clone()));
    reader.within = Duration::from_millis(4);
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Late));
    assert!(left.borrow().len() > 3, "it waited for the end");
}

#[test]
fn the_mails_of_a_folder_are_counted_by_their_numbers() {
    let answer = "* SEARCH 9 5 5\r\n* 4 EXISTS\r\nm1 OK done\r\n";
    let (script, mut reader) = talk(&[answer, "* SEARCH\r\nm2 OK done\r\n"]);
    assert_eq!(finish(reader.uids()), Ok(vec![uid(5), uid(9)]));
    assert_eq!(finish(reader.uids()), Ok(Vec::new()));
    assert!(
        script.said().contains("UID SEARCH ALL"),
        "{}",
        script.said()
    );
}

fn folders(lines: &[&str]) -> Vec<(String, String, String)> {
    let lines = lines.iter().map(|line| format!("* LIST {line}\r\n"));
    let answer = format!("{}m1 OK done\r\n", lines.collect::<String>());
    let found = finish(talk(&[&answer]).1.folders()).unwrap();
    let found = found.into_iter().map(|one| (one.far, one.name, one.kind));
    found.collect()
}

fn named(lines: &[&str]) -> Vec<String> {
    let found = folders(lines).into_iter();
    found
        .map(|(_, name, kind)| format!("{kind} {name}"))
        .collect()
}

#[test]
fn folders_get_their_place_by_what_the_server_says_they_are() {
    let found = folders(&[
        "(\\HasNoChildren) \"/\" INBOX",
        "(\\Sent) \"/\" \"Gesendet\"",
        "(\\Junk) \"/\" Werbung",
        "() \"/\" \"Rechnungen/B&APw-ro\"",
        "(\\Noselect) \"/\" Rechnungen",
        "(\\NonExistent) \"/\" Weg",
        "(\\Flagged) \"/\" Markiert",
        "(\\Important) \"/\" Wichtig",
        "(\\All) \"/\" Alle",
    ]);
    let found: Vec<_> = found
        .iter()
        .map(|(far, name, kind)| (far.as_str(), name.as_str(), kind.as_str()))
        .collect();
    let expected = [
        ("INBOX", "INBOX", "inbox"),
        ("Gesendet", "Gesendet", "sent"),
        ("Rechnungen/Büro", "Rechnungen/Büro", "folder"),
        ("Alle", "Alle", "archive"),
        ("Werbung", "Werbung", "spam"),
    ];
    assert_eq!(found, expected);
}

#[test]
fn folders_without_a_word_about_them_are_known_by_their_names() {
    let found = named(&[
        "() \".\" INBOX",
        "() \".\" \"INBOX.Entw&APw-rfe\"",
        "() \".\" \"INBOX.Gesendete Objekte\"",
        "() \".\" INBOX.Spamverdacht",
        "() \".\" \"INBOX.Gel&APY-scht\"",
        "() \".\" INBOX.Kunden.Ada",
    ]);
    let expected = [
        "inbox INBOX",
        "drafts Entwürfe",
        "sent Gesendete Objekte",
        "folder Kunden/Ada",
        "spam Spamverdacht",
        "trash Gelöscht",
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_second_folder_of_a_kind_stays_a_folder() {
    let found = named(&[
        "() \"/\" Sent",
        "(\\Sent) \"/\" Versandt",
        "(\\All) \"/\" Alle",
        "(\\Archive) \"/\" Archiv",
    ]);
    assert_eq!(
        found,
        [
            "sent Versandt",
            "folder Sent 2",
            "folder Alle",
            "archive Archiv"
        ]
    );
}

#[test]
fn odd_names_of_folders_are_cleaned_and_kept_apart() {
    let long = format!("() \"/\" \"{}\"", "ä".repeat(300).replace('ä', "&AOQ-"));
    let found = named(&[
        "() \"/\" \"a//b/ \"",
        "() \"/\" \"A/B\"",
        "() NIL \"x/y\"",
        "() \"/\" \"/\"",
        "() \"/\" Trash/Sent",
        &long,
    ]);
    assert_eq!(
        found[..4],
        [
            "folder a/b",
            "folder A/B 2",
            "folder x-y",
            "folder Trash/Sent"
        ]
    );
    assert!(found[4].len() <= 262, "{}", found[4].len());
}

#[test]
fn more_folders_than_a_mailbox_holds_are_left_out() {
    let lines: Vec<String> = (0..900).map(|at| format!("() \"/\" F{at}")).collect();
    let mut lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    lines.push("() \"/\" INBOX");
    let found = named(&lines);
    assert_eq!((found.len(), found[0].as_str()), (400, "inbox INBOX"));
}
