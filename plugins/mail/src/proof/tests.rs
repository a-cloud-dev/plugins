use std::collections::BTreeMap;
use std::net::IpAddr;

use super::*;
use crate::wire::script::finish;

#[derive(Default)]
struct World {
    texts: BTreeMap<String, Vec<String>>,
    servers: BTreeMap<String, Vec<String>>,
    hosts: BTreeMap<String, Vec<IpAddr>>,
    silent: Vec<String>,
}

impl World {
    fn text(mut self, name: &str, text: &str) -> Self {
        let all = self.texts.entry(name.to_owned()).or_default();
        all.push(text.to_owned());
        self
    }

    fn host(mut self, name: &str, ip: &str) -> Self {
        let all = self.hosts.entry(name.to_owned()).or_default();
        all.push(ip.parse().unwrap());
        self
    }

    fn server(mut self, domain: &str, name: &str) -> Self {
        let all = self.servers.entry(domain.to_owned()).or_default();
        all.push(name.to_owned());
        self
    }

    fn silent(mut self, name: &str) -> Self {
        self.silent.push(name.to_owned());
        self
    }

    fn heard<T: Clone>(&self, all: &BTreeMap<String, Vec<T>>, name: &str) -> Result<Vec<T>> {
        match self.silent.iter().any(|one| one == name) {
            true => Err(Error::internal("nobody answers")),
            false => Ok(all.get(name).cloned().unwrap_or_default()),
        }
    }
}

impl Names for World {
    async fn txt(&self, name: &str) -> Result<Vec<String>> {
        self.heard(&self.texts, name)
    }

    async fn mx(&self, domain: &str) -> Result<Vec<String>> {
        self.heard(&self.servers, domain)
    }

    async fn addresses(&self, name: &str) -> Result<Vec<IpAddr>> {
        self.heard(&self.hosts, name)
    }
}

const KEY: &str = include_str!("samples/key.txt");
const RELAXED: &[u8] = include_bytes!("samples/relaxed.eml");
const SIMPLE: &[u8] = include_bytes!("samples/simple.eml");
const MIXED: &[u8] = include_bytes!("samples/mixed.eml");

fn keys() -> World {
    World::default().text("boat._domainkey.example.com", KEY)
}

fn proved(world: &World, sender: &str, ip: &str, mail: &[u8], size: usize) -> Proof {
    let mut witness = Witness::default();
    for piece in mail.chunks(size) {
        witness.feed(piece);
    }
    let claim = Claim {
        ip: ip.parse().ok(),
        helo: "mx.example.net",
        sender,
    };
    finish(prove(world, &claim, &witness.end()))
}

fn dkim(world: &World, mail: &[u8]) -> Outcome {
    proved(world, "", "192.0.2.7", mail, mail.len()).dkim
}

fn changed(mail: &[u8], old: &str, new: &str) -> Vec<u8> {
    let text = String::from_utf8(mail.to_vec()).unwrap();
    assert!(text.contains(old), "{old}");
    text.replacen(old, new, 1).into_bytes()
}

#[test]
fn a_foreign_signature_holds_in_every_form_and_cut_anywhere() {
    for mail in [RELAXED, SIMPLE, MIXED] {
        for size in [1, 3, 64, 100_000] {
            let proof = proved(&keys(), "", "192.0.2.7", mail, size);
            assert_eq!(proof.dkim, Outcome::Pass, "{size}");
            assert_eq!(proof.signed, "example.com");
        }
    }
}

#[test]
fn a_change_breaks_the_signature() {
    for (old, new) in [
        ("by the pier", "by the pear"),
        ("Subject:  A", "Subject:  B"),
        ("To: ada", "To: ben"),
        ("X-Boat: one", "X-Boat: 1"),
        ("From:", "X-Boat: three\r\nFrom:"),
    ] {
        let mail = changed(RELAXED, old, new);
        assert_eq!(dkim(&keys(), &mail), Outcome::Fail, "{old}");
    }
    let spaced = changed(RELAXED, "Subject:  A  walk", "subject: A walk");
    assert_eq!(dkim(&keys(), &spaced), Outcome::Pass);
    let spaced = changed(SIMPLE, "Subject:  A  walk", "Subject: A walk");
    assert_eq!(dkim(&keys(), &spaced), Outcome::Fail);
}

#[test]
fn a_key_that_is_gone_or_unheard_is_told_apart() {
    let name = "boat._domainkey.example.com";
    assert_eq!(dkim(&World::default(), RELAXED), Outcome::Fail);
    assert_eq!(dkim(&keys().silent(name), RELAXED), Outcome::Later);
    let withdrawn = World::default().text(name, "v=DKIM1; p=");
    assert_eq!(dkim(&withdrawn, RELAXED), Outcome::Fail);
    assert_eq!(
        dkim(&keys(), b"From: a@example.com\r\n\r\nHi"),
        Outcome::None
    );
    assert_eq!(dkim(&keys(), b"\r\n\r\n"), Outcome::None);
}

fn spf(world: &World, ip: &str) -> Outcome {
    proved(world, "lena@example.com", ip, b"\r\n", 9).spf
}

fn house() -> World {
    World::default()
        .host("example.com", "192.0.2.1")
        .server("example.com", "mx.example.com")
        .host("mx.example.com", "192.0.2.2")
        .host("mx.example.com", "2001:db8::2")
        .host("7.2.0.192.lena.list.example.net", "127.0.0.2")
        .text("_spf.example.net", "v=spf1 ip4:198.51.100.0/24 -all")
        .text("loop.example.com", "v=spf1 include:loop.example.com -all")
}

fn judge_all(cases: &[(&str, &str, Outcome)]) {
    for (record, ip, wanted) in cases {
        let world = house().text("example.com", record);
        assert_eq!(spf(&world, ip), *wanted, "{record} {ip}");
    }
}

#[test]
fn a_domain_names_its_servers_by_address_and_name() {
    judge_all(&[
        ("v=spf1 a -all", "192.0.2.1", Outcome::Pass),
        ("v=spf1 a -all", "192.0.2.3", Outcome::Fail),
        ("v=spf1 a/30 ~all", "192.0.2.3", Outcome::Pass),
        ("v=spf1 mx ~all", "192.0.2.2", Outcome::Pass),
        ("v=spf1 mx//64 ~all", "2001:db8::9", Outcome::Pass),
        ("v=spf1 mx ~all", "192.0.2.9", Outcome::Soft),
        (
            "v=spf1 ip6:2001:db8::/32 ?all",
            "2001:db8:1::9",
            Outcome::Pass,
        ),
        (
            "v=spf1 ip6:2001:db8::/32 ?all",
            "192.0.2.9",
            Outcome::Neutral,
        ),
        ("v=spf1 ip4:192.0.2.0/24", "192.0.2.200", Outcome::Pass),
        ("v=spf1 ip4:192.0.2.0/24", "192.0.3.200", Outcome::Neutral),
    ]);
}

#[test]
fn a_domain_names_its_servers_by_the_record_of_another() {
    judge_all(&[
        (
            "v=spf1 include:_spf.example.net -all",
            "198.51.100.9",
            Outcome::Pass,
        ),
        (
            "v=spf1 include:_spf.example.net -all",
            "192.0.2.9",
            Outcome::Fail,
        ),
        (
            "v=spf1 include:none.example.net -all",
            "192.0.2.9",
            Outcome::Broken,
        ),
        (
            "v=spf1 redirect=_spf.example.net",
            "198.51.100.9",
            Outcome::Pass,
        ),
        (
            "v=spf1 redirect=_spf.example.net",
            "192.0.2.9",
            Outcome::Fail,
        ),
        (
            "v=spf1 exists:%{ir}.%{l}.list.example.net -all",
            "192.0.2.7",
            Outcome::Pass,
        ),
        (
            "v=spf1 exists:%{ir}.%{l}.list.example.net -all",
            "192.0.2.8",
            Outcome::Fail,
        ),
        (
            "v=spf1 include:loop.example.com",
            "192.0.2.8",
            Outcome::Broken,
        ),
        ("V=SPF1 -ALL", "192.0.2.8", Outcome::Fail),
        ("v=spf1 nonsense -all", "192.0.2.8", Outcome::Broken),
        ("v=spf1 ip4:192.0.2.0/33 -all", "192.0.2.8", Outcome::Broken),
        ("v=spf10 -all", "192.0.2.8", Outcome::None),
    ]);
}

#[test]
fn two_records_or_a_silent_server_name_nobody() {
    let twice = house()
        .text("example.com", "v=spf1 a")
        .text("example.com", "v=spf1 mx");
    assert_eq!(spf(&twice, "192.0.2.1"), Outcome::Broken);
    let silent = house()
        .text("example.com", "v=spf1 mx")
        .silent("example.com");
    assert_eq!(spf(&silent, "192.0.2.1"), Outcome::Later);
}

fn judged(world: &World, sender: &str, from: &str) -> Proof {
    let mail = format!("From: <{from}>\r\n\r\nHi\r\n");
    proved(world, sender, "192.0.2.1", mail.as_bytes(), 999)
}

fn sent_from(domain: &str) -> World {
    World::default().text(domain, "v=spf1 ip4:192.0.2.1 -all")
}

#[test]
fn a_forged_sender_is_told_from_a_real_one() {
    let bank = |rule: &str| sent_from("example.net").text("_dmarc.example.com", rule);
    let forged = |rule: &str| judged(&bank(rule), "x@example.net", "lena@example.com");
    let proof = forged("v=DMARC1; p=reject");
    assert_eq!((proof.spf, proof.dmarc), (Outcome::Pass, Outcome::Fail));
    assert!(proof.is_forged());
    assert!(forged("v=DMARC1; p=quarantine").is_forged());
    assert!(!forged("v=DMARC1; p=none").is_forged());
    assert!(!forged("v=DMARC1; p=quarantine; t=y").is_forged());
    assert_eq!(forged("p=reject; v=DMARC1").dmarc, Outcome::None);

    let own = sent_from("example.com").text("_dmarc.example.com", "v=DMARC1; p=reject");
    let real = judged(&own, "x@example.com", "lena@example.com");
    assert_eq!(real.dmarc, Outcome::Pass);
    let unheard = own.silent("example.com");
    let unheard = judged(&unheard, "x@example.com", "lena@example.com");
    assert_eq!(unheard.dmarc, Outcome::Later);
}

#[test]
fn a_rule_holds_for_everything_beneath_a_domain() {
    let rule = |text: &str| sent_from("post.example.com").text("_dmarc.example.com", text);
    let proof = |world: &World| judged(world, "x@post.example.com", "lena@shop.example.com");
    assert_eq!(proof(&rule("v=DMARC1; p=reject")).dmarc, Outcome::Pass);
    let strict = proof(&rule("v=DMARC1; p=reject; sp=none; aspf=s"));
    assert_eq!((strict.dmarc, strict.wish), (Outcome::Fail, Wish::Nothing));

    let shared =
        sent_from("one.host.example").text("_dmarc.host.example", "v=DMARC1; p=reject; psd=y");
    let other = judged(&shared, "x@one.host.example", "lena@two.host.example");
    assert!(other.is_forged());
    let same = judged(&shared, "x@one.host.example", "lena@a.one.host.example");
    assert_eq!(same.dmarc, Outcome::Pass);
}

#[test]
fn a_signature_of_the_same_house_is_enough() {
    let world = keys().text("_dmarc.example.com", "v=DMARC1; p=reject");
    let proof = proved(&world, "x@example.net", "192.0.2.9", RELAXED, 50);
    assert_eq!(
        (proof.from.as_str(), proof.dmarc),
        ("news.example.com", Outcome::Pass)
    );
    let broken = changed(RELAXED, "pier", "pear");
    assert!(proved(&world, "x@example.net", "192.0.2.9", &broken, 50).is_forged());
}

#[test]
fn two_senders_prove_nothing_and_the_line_is_safe() {
    let world = sent_from("example.com").text("_dmarc.example.com", "v=DMARC1; p=reject");
    let two = b"From: <a@example.com>\r\nFrom: <b@example.com>\r\n\r\n";
    let proof = proved(&world, "x@example.com", "192.0.2.1", two, 99);
    assert_eq!((proof.from.as_str(), proof.dmarc), ("", Outcome::None));
    let proof = Proof {
        mailed: "a b\r\nX: 1".to_owned(),
        ..proof
    };
    let line = proof.line("mail.example.org");
    assert!(line.contains("spf=pass smtp.mailfrom=unknown;\r\n\tdkim=none"));
}

#[test]
fn a_mail_without_a_sender_is_never_certain() {
    let proof = |from: &str| Proof {
        from: from.to_owned(),
        dmarc: Outcome::Pass,
        ..Proof::default()
    };
    assert!(proof("example.com").is_certain());
    assert!(!proof("").is_certain());
}
