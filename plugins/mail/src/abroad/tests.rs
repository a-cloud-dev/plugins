use std::cell::RefCell;

use acloud::prelude::*;

use super::dots::Dots;
use super::{Fate, Host, Known, Load, Road, Roads, Source, carry, order};
use crate::wire::script::{Script, finish};

impl Road for Script {
    async fn encrypt(&mut self) -> Result<()> {
        self.lock()
    }
}

struct Letter(&'static [u8]);

impl Source for Letter {
    async fn may_finish(&self) -> bool {
        true
    }

    async fn piece(&self, _: &Load, start: u64) -> Result<Vec<u8>> {
        let rest = &self.0[usize::try_from(start)?..];
        Ok(rest[..rest.len().min(7)].to_vec())
    }
}

struct World {
    hosts: Vec<(u16, &'static str)>,
    roads: RefCell<Vec<(&'static str, Script)>>,
    asked: RefCell<Vec<String>>,
}

impl Roads for World {
    type Road = Script;

    async fn hosts(&self, _: &str) -> Result<Known> {
        let named = |(preference, name): &(u16, &str)| Host {
            preference: *preference,
            name: (*name).to_owned(),
        };
        Ok(match self.hosts.is_empty() {
            true => Known::Itself,
            false => Known::Hosts(self.hosts.iter().map(named).collect()),
        })
    }

    async fn open(&self, host: &str) -> Result<Script> {
        self.asked.borrow_mut().push(host.to_owned());
        let mut roads = self.roads.borrow_mut();
        let at = roads.iter().position(|(name, _)| *name == host);
        at.map(|at| roads.remove(at).1).ok_or_else(Error::not_found)
    }
}

const MAIL: &[u8] = b"Subject: Boat\r\n\r\n.At noon\nBye";

fn load(to: &[&str]) -> Load {
    Load {
        errand: 1,
        sender: "ada@example.org".to_owned(),
        domain: "example.com".to_owned(),
        to: to.iter().map(|one| (*one).to_owned()).collect(),
        size: MAIL.len() as u64,
    }
}

fn went(
    hosts: &[(u16, &'static str)],
    roads: &[(&'static str, &Script)],
    to: &[&str],
) -> (Vec<Fate>, Vec<String>) {
    let world = World {
        hosts: hosts.to_vec(),
        roads: RefCell::new(
            roads
                .iter()
                .map(|(name, road)| (*name, (*road).clone()))
                .collect(),
        ),
        asked: RefCell::default(),
    };
    let fates = finish(carry(&world, &Letter(MAIL), "mail.example.org", &load(to)));
    (fates, world.asked.into_inner())
}

fn server(lines: &[&str]) -> Script {
    let lines: Vec<&[u8]> = lines.iter().map(|line| line.as_bytes()).collect();
    Script::new(&lines, false)
}

const OFFERS: &str = "250-mx.example.com\r\n250-SIZE 1000\r\n250-8BITMIME\r\n250 STARTTLS\r\n";

#[test]
fn a_mail_is_handed_over_encrypted_and_dotted() {
    let mx = server(&[
        "220 mx.example.com\r\n",
        OFFERS,
        "220 go\r\n",
        OFFERS,
        "250 ok\r\n",
        "250 ok\r\n",
        "550 5.1.1 nobody\r\n",
        "354 go\r\n",
        "250 2.0.0 queued\r\n",
    ]);
    let to = ["lena@example.com", "gone@example.com"];
    let (fates, asked) = went(
        &[(20, "late.example.com"), (10, "MX.example.com.")],
        &[("mx.example.com", &mx)],
        &to,
    );
    assert_eq!(
        fates,
        [Fate::Taken, Fate::Never("550 5.1.1 nobody".to_owned())]
    );
    assert_eq!(asked, ["mx.example.com"]);
    assert_eq!(
        mx.said(),
        "EHLO mail.example.org\r\nSTARTTLS\r\n[locked]EHLO mail.example.org\r\n\
         MAIL FROM:<ada@example.org> SIZE=29 BODY=8BITMIME\r\nRCPT TO:<lena@example.com>\r\n\
         RCPT TO:<gone@example.com>\r\nDATA\r\nSubject: Boat\r\n\r\n..At noon\r\nBye\r\n.\r\nQUIT\r\n"
    );
}

#[test]
fn a_lock_that_fails_is_tried_again_without() {
    let broken = server(&["220 hi\r\n", OFFERS, "220 go\r\n"]);
    broken.jam();
    let plain = server(&[
        "220 hi\r\n",
        OFFERS,
        "250 ok\r\n",
        "250 ok\r\n",
        "354 go\r\n",
        "250 ok\r\n",
    ]);
    let (fates, asked) = went(
        &[],
        &[("example.com", &broken), ("example.com", &plain)],
        &["lena@example.com"],
    );
    assert_eq!(fates, [Fate::Taken]);
    assert_eq!(asked, ["example.com", "example.com"]);
    assert!(!plain.said().contains("STARTTLS"));
}

#[test]
fn the_next_server_is_asked_and_a_later_stays_a_later() {
    let busy = server(&["554 not today\r\n"]);
    let grey = server(&[
        "220 hi\r\n",
        "500 what\r\n",
        "250 old\r\n",
        "250 ok\r\n",
        "451 4.7.1 come\x07 back\r\n",
    ]);
    let hosts = [
        (1, "a.example.com"),
        (2, "b.example.com"),
        (3, "c.example.com"),
    ];
    let roads = [("a.example.com", &busy), ("c.example.com", &grey)];
    let (fates, asked) = went(&hosts, &roads, &["lena@example.com"]);
    assert_eq!(fates, [Fate::Later("451 4.7.1 come  back".to_owned())]);
    assert_eq!(asked, ["a.example.com", "b.example.com", "c.example.com"]);
    assert!(
        grey.said()
            .contains("HELO mail.example.org\r\nMAIL FROM:<ada@example.org>\r\n")
    );

    let busy = server(&["554 not today\r\n"]);
    let (fates, _) = went(&[], &[("example.com", &busy)], &["lena@example.com"]);
    assert_eq!(fates, [Fate::Later("554 not today".to_owned())]);
}

#[test]
fn what_is_too_large_or_breaks_off_is_said() {
    let small = server(&["220 hi\r\n", "250-hi\r\n250 SIZE 10\r\n"]);
    let (fates, _) = went(&[], &[("example.com", &small)], &["lena@example.com"]);
    assert!(matches!(&fates[0], Fate::Never(reason) if reason.contains("larger")));
    let cut = server(&[
        "220 hi\r\n",
        "250 hi\r\n",
        "250 ok\r\n",
        "250 ok\r\n",
        "354 go\r\n",
    ]);
    let (fates, _) = went(&[], &[("example.com", &cut)], &["lena@example.com"]);
    assert!(matches!(&fates[0], Fate::Later(reason) if reason.contains("broke off")));
    let endless = "250-more\r\n".repeat(200);
    let odd = server(&["220 hi\r\n", &endless]);
    let (fates, _) = went(&[], &[("example.com", &odd)], &["lena@example.com"]);
    assert!(matches!(&fates[0], Fate::Later(reason) if reason.contains("without an end")));
}

#[test]
fn a_domain_without_mail_is_never_asked() {
    let closed = [(0, ".")];
    let (fates, asked) = went(&closed, &[], &["lena@example.com"]);
    assert_eq!(
        fates,
        [Fate::Never("the domain does not accept mail".to_owned())]
    );
    assert!(asked.is_empty());
    let nowhere = order("example.con", Known::Nowhere);
    assert_eq!(
        nowhere,
        Err(Fate::Never("the domain could not be found".to_owned()))
    );
    let host = |name: &str| Host {
        preference: 1,
        name: name.to_owned(),
    };
    let odd = vec![
        host("a b"),
        host("10.0.0.1:25"),
        host("ok.example.com"),
        host("OK.example.com."),
    ];
    assert_eq!(
        order("example.com", Known::Hosts(odd)),
        Ok(vec!["ok.example.com".to_owned()])
    );
}

#[test]
fn lines_end_right_wherever_the_pieces_break() {
    let whole = b".\r\n..\n.x\ry\r\n.";
    for size in 1..whole.len() {
        let (mut dots, mut out) = (Dots::default(), Vec::new());
        for some in whole.chunks(size) {
            dots.feed(some, &mut out);
        }
        dots.end(&mut out);
        assert_eq!(out, b"..\r\n...\r\n..x\r\ny\r\n..\r\n.\r\n", "{size}");
    }
}
