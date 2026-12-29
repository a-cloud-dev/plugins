use std::cell::RefCell;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Duration;

use acloud::prelude::*;

use super::{Broken, Known, Opened, PIECE, Reader};
use crate::smtp;
use crate::wire::script::{Script, finish};
use crate::wire::{More, Way};

const HELLO: &str = "* OK ready\r\n";
const IN: &str = "m1 OK welcome\r\n";

fn uid(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

fn talk(answers: &[&str]) -> (Script, Reader<Script>) {
    let input = [HELLO, IN].into_iter().chain(answers.iter().copied());
    let input: Vec<&[u8]> = input.map(str::as_bytes).collect();
    let script = Script::new(&input, true);
    let reader = finish(Reader::begin(script.clone(), "ada", "word"));
    (script, reader.unwrap())
}

fn begun(answers: &[&str]) -> Broken {
    let input: Vec<&[u8]> = answers.iter().map(|one| one.as_bytes()).collect();
    let begun = finish(Reader::begin(Script::new(&input, true), "ada", "word"));
    begun.err().expect("no beginning")
}

fn listed(answer: &str) -> Result<Vec<Known>, Broken> {
    finish(talk(&[answer]).1.list(uid(5), uid(9)))
}

fn mail_of(answers: &[&str]) -> Result<Vec<u8>, Broken> {
    let mut mail = Vec::new();
    let (_, mut reader) = talk(answers);
    let read = finish(reader.mail(uid(5), |some| {
        mail.extend_from_slice(some);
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
        let start = [HELLO, IN].iter().chain(start).rev();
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
    let mut reader = finish(Reader::begin(Endless::new(start, then), "ada", "word")).unwrap();
    finish(reader.list(uid(5), uid(9))).unwrap_err()
}

#[test]
fn a_folder_is_opened_listed_and_read() {
    let open = "* 2 EXISTS\r\n* OK [UIDVALIDITY 7] x\r\n* OK [UIDNEXT 10] x\r\nm2 OK done\r\n";
    let list = "* 1 FETCH (UID 5 FLAGS (\\Seen $Work) RFC822.SIZE 4)\r\n\
        * 2 FETCH (UID 9 FLAGS () RFC822.SIZE 6)\r\nm3 OK done\r\n";
    let body = "* 1 FETCH (UID 5 BODY[]<0> {4}\r\nBoat)\r\nm4 OK done\r\n";
    let (script, mut reader) = talk(&[open, list, body]);

    let opened = finish(reader.open("INBOX")).unwrap();
    let known = finish(reader.list(uid(5), uid(9))).unwrap();
    let mut mail = Vec::new();
    let size = finish(reader.mail(uid(5), |some| {
        mail.extend_from_slice(some);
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
    assert_eq!((size, mail.as_slice()), (Ok(4), &b"Boat"[..]));
    let said = script.said();
    assert!(
        said.contains("UID FETCH 5:9 (UID FLAGS RFC822.SIZE)"),
        "{said}"
    );
    assert!(said.contains("BODY.PEEK[]<0.524288>"), "{said}");
}

#[test]
fn a_refusal_is_told_in_short_and_without_signs_of_control() {
    let long = "no ".repeat(500);
    let Broken::Refused(said) =
        begun(&[HELLO, &format!("m1 NO [AUTHENTICATIONFAILED] {long}\r\n")])
    else {
        panic!("not refused");
    };
    assert!(said.starts_with("no no") && said.len() <= 200, "{said}");
}

#[test]
fn a_server_that_goes_or_greets_oddly_is_left() {
    assert_eq!(begun(&["* BYE too many\r\n"]), Broken::Gone);
    assert_eq!(begun(&["* PREAUTH come in\r\n"]), Broken::Odd);
    assert_eq!(begun(&["220 mail.example.com ESMTP\r\n"]), Broken::Odd);
    assert_eq!(begun(&["* OK {9999999}\r\n"]), Broken::Odd);
    assert_eq!(begun(&[HELLO, "* BYE\r\n"]), Broken::Gone);
    assert_eq!(begun(&[HELLO, "* BYE off\r\n"]), Broken::Gone);
    assert_eq!(begun(&[HELLO]), Broken::Gone);
}

#[test]
fn an_answer_to_something_else_ends_nothing() {
    let answer =
        "m1 OK late\r\nx9 NO other\r\n* 1 FETCH (UID 5 FLAGS () RFC822.SIZE 4)\r\nm2 OK done\r\n";
    assert_eq!(listed(answer).unwrap().len(), 1);
    assert_eq!(listed("m1 OK late\r\n").unwrap_err(), Broken::Gone);
}

#[test]
fn what_was_not_asked_for_is_left_out() {
    let answer = "* 9 EXISTS\r\n* 3 EXPUNGE\r\n* LIST () \"/\" \"Odd\"\r\n* ???\r\n\
        * 1 FETCH (UID 5 FLAGS () RFC822.SIZE 4)\r\n* 2 FETCH (FLAGS (\\Seen))\r\n\
        * 3 FETCH (UID 77 FLAGS () RFC822.SIZE 4)\r\nm2 OK done\r\n";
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
        let answer = format!("{start}{deep}\r\nm2 OK done\r\n");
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
    assert_eq!(endless(&[], "m1 OK late\r\n"), Broken::TooMuch);
    let line = "* 1 FETCH (UID 5 FLAGS () RFC822.SIZE 4)\r\n";
    assert_eq!(endless(&[], line), Broken::TooMuch);
}

fn piece(tag: u32, start: u32, of: u32, size: usize) -> String {
    let body = "x".repeat(size);
    format!("* 1 FETCH (UID {of} BODY[]<{start}> {{{size}}}\r\n{body})\r\nm{tag} OK done\r\n")
}

#[test]
fn a_large_mail_comes_in_pieces() {
    let whole = PIECE as usize;
    let answers = [piece(2, 0, 5, whole), piece(3, PIECE, 5, 10)];
    let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
    assert_eq!(mail_of(&answers).unwrap().len(), whole + 10);
    let nothing = "* 1 FETCH (UID 5 BODY[]<524288> NIL)\r\nm3 OK done\r\n";
    assert_eq!(mail_of(&[answers[0], nothing]).unwrap().len(), whole);
}

#[test]
fn a_mail_without_an_end_is_given_up() {
    let most = smtp::LARGEST / PIECE as usize + 3;
    let answers = (0..most).map(|at| {
        let at = u32::try_from(at).unwrap();
        piece(at + 2, at * PIECE, 5, PIECE as usize)
    });
    let answers: Vec<String> = answers.collect();
    let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
    assert_eq!(mail_of(&answers).unwrap_err(), Broken::TooMuch);
}

#[test]
fn only_the_asked_piece_of_the_asked_mail_is_taken() {
    assert_eq!(mail_of(&[&piece(2, 0, 6, 4)]).unwrap_err(), Broken::Odd);
    assert_eq!(mail_of(&[&piece(2, 9, 5, 4)]).unwrap_err(), Broken::Odd);
    let long = PIECE as usize + 1;
    assert_eq!(
        mail_of(&[&piece(2, 0, 5, long)]).unwrap_err(),
        Broken::TooMuch
    );
    let gone = "* 1 FETCH (UID 5 BODY[]<0> NIL)\r\nm2 OK done\r\n";
    assert_eq!(mail_of(&[gone]).unwrap_err(), Broken::Odd);
    assert_eq!(mail_of(&["m2 OK done\r\n"]).unwrap_err(), Broken::Odd);
    let cut = "* 1 FETCH (UID 5 BODY[]<0> {40}\r\nBoa";
    assert_eq!(mail_of(&[cut]).unwrap_err(), Broken::Gone);
}

#[test]
fn after_a_break_nothing_more_is_asked() {
    let (script, mut reader) = talk(&["garbage\r\n", "m3 OK done\r\n"]);
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Odd));
    let said = script.said();
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Gone));
    assert_eq!(script.said(), said);
}

#[test]
fn a_password_cannot_smuggle_a_command() {
    let input = [HELLO.as_bytes(), b"+ go\r\n", b"m1 OK welcome\r\n"];
    let script = Script::new(&input, true);
    let begun = finish(Reader::begin(script.clone(), "ada", "a\r\nm9 DELETE INBOX"));
    assert!(begun.is_ok());
    assert!(script.said().contains("{18}\r\n"), "{}", script.said());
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
    let answers = format!("{HELLO}{IN}* 1 EXISTS\r\n").into_bytes();
    let left = Rc::new(RefCell::new(answers));
    let mut reader = finish(Reader::begin(Dripping(left.clone()), "ada", "word")).unwrap();
    reader.within = Duration::from_millis(4);
    assert_eq!(finish(reader.list(uid(5), uid(9))), Err(Broken::Late));
    assert!(left.borrow().len() > 3, "it waited for the end");
}
