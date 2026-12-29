use std::future::Future;
use std::num::NonZeroU32;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use acloud::blobs;
use acloud::prelude::*;
use acloud::testing::Client;
use mail::connected;
use mail::foreign::{Broken, PIECE, Reader};
use mail::wire::{More, Way};

use super::kit::Post;
use super::programs::{MANY, PLAIN, Program};

struct Line(Client);

impl Way for Line {
    async fn more(&mut self, _: Duration) -> Result<More> {
        let data = self.0.received()?;
        Ok(match (data.is_empty(), self.0.is_closed()) {
            (false, _) => More::Data(data),
            (true, true) => More::Gone,
            (true, false) => More::Late,
        })
    }

    async fn send(&mut self, data: &[u8]) -> Result<()> {
        self.0.send(data)
    }
}

fn now<T>(work: impl Future<Output = T>) -> T {
    match pin!(work).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(found) => found,
        Poll::Pending => panic!("it waits"),
    }
}

fn reader(post: &mut Post, password: &str) -> Result<Reader<Line>, Broken> {
    let line = Line(post.app.connect(993).unwrap());
    now(Reader::begin(line, "ada", password))
}

fn all(reader: &mut Reader<Line>) -> Vec<(Vec<String>, Vec<u8>)> {
    let last = NonZeroU32::new(100).unwrap();
    let known = now(reader.list(NonZeroU32::MIN, last)).unwrap();
    let whole = known.into_iter().map(|one| {
        let mut mail = Vec::new();
        let size = now(reader.mail(one.uid, |some| {
            mail.extend_from_slice(some);
            Ok(())
        }));
        assert_eq!(size, Ok(one.size));
        (one.flags, mail)
    });
    whole.collect()
}

#[test]
fn mails_of_our_own_server_come_whole_with_their_flags() {
    let mut post = Post::start();
    let mut program = Program::connect(&mut post);
    let large = format!("{PLAIN}{}", "All the words of the sea.\r\n".repeat(50_000));
    program.append("INBOX", "()", PLAIN);
    program.append("INBOX", "(\\Seen \\Flagged $Work)", MANY);
    program.append("INBOX", "()", &large);

    let mut reader = reader(&mut post, "word").unwrap();
    let opened = now(reader.open("INBOX")).unwrap();
    let mails = all(&mut reader);

    assert_eq!((opened.count, opened.next), (3, Some(4)));
    assert!(opened.validity > 0);
    let bodies: Vec<&[u8]> = mails.iter().map(|(_, mail)| mail.as_slice()).collect();
    let sent = [PLAIN, MANY, &large].map(str::as_bytes);
    assert!(bodies == sent);
    assert!(
        mails[0].0.iter().all(|flag| flag != "\\Seen"),
        "{:?}",
        mails[0].0
    );
    for flag in ["\\Seen", "\\Flagged", "$work"] {
        assert!(mails[1].0.iter().any(|one| one == flag), "{:?}", mails[1].0);
    }
    assert_eq!(post.app.badge().unwrap(), 2);
}

#[test]
fn a_folder_with_an_umlaut_opens_and_a_missing_one_is_refused() {
    let mut post = Post::start();
    Program::connect(&mut post).done("CREATE \"Entw&APw-rfe &- mehr\"");
    let mut reader = reader(&mut post, "word").unwrap();
    assert!(matches!(
        now(reader.open("Nowhere")),
        Err(Broken::Refused(_))
    ));
    assert_eq!(now(reader.open("Entwürfe & mehr")).unwrap().count, 0);
}

#[test]
fn a_wrong_password_is_a_refusal() {
    let mut post = Post::start();
    drop(Program::connect(&mut post));
    let refused = reader(&mut post, "wrong").err();
    assert!(matches!(refused, Some(Broken::Refused(_))), "{refused:?}");
}

#[test]
fn a_mail_that_was_read_shows_in_the_connected_mailbox() {
    let mut post = Post::start_connected();
    let mut program = Program::connect(&mut post);
    program.append("Archive", "()", PLAIN);
    let mut reader = reader(&mut post, "word").unwrap();
    now(reader.open("Archive")).unwrap();
    let owner = post.owner();
    for (_, mail) in all(&mut reader) {
        let arrived = post.app.run(|| {
            let blob = blobs::store("message.eml", "message/rfc822", &mail)?;
            connected::arrive(&owner, blob)
        });
        arrived.unwrap();
    }
    assert_eq!(post.subjects("/"), ["Boat"]);
    post.whose = None;
    assert!(post.subjects("/").is_empty());
}

#[test]
fn a_mail_that_ends_with_a_piece_comes_whole() {
    let mut post = Post::start();
    let mut program = Program::connect(&mut post);
    let exact = format!("{PLAIN}{}", "x".repeat(PIECE as usize - PLAIN.len()));
    program.append("INBOX", "()", &exact);
    let mut reader = reader(&mut post, "word").unwrap();
    now(reader.open("INBOX")).unwrap();
    assert!(all(&mut reader)[0].1 == exact.as_bytes());
}
