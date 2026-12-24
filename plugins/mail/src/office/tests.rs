use acloud::prelude::*;
use acloud::testing::TestApp;

use super::*;
use crate::smtp::{Handed, Reply};
use crate::store::{
    self, Wish,
    tables::{Address, Domain, NewAddress, NewDomain, NewRule},
};

fn app() -> TestApp {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).unwrap();
    app.run(|| {
        let domain = Domain::insert(NewDomain {
            name: "example.org".to_owned(),
            enabled: true,
        })?;
        for (local, person) in [("ada", "1"), ("a.berg", "1"), ("ben", "2")] {
            Address::insert(NewAddress {
                domain: domain.id.into(),
                local: local.to_owned(),
                person: person.to_owned(),
                main: true,
            })?;
        }
        Ok(())
    })
    .unwrap();
    app
}

fn handed(to: &[&str], text: &str) -> Receiving {
    Receiving {
        host: "mail.example.org".to_owned(),
        mail: Handed {
            from: "lena@example.com".to_owned(),
            to: to.iter().map(|one| (*one).to_owned()).collect(),
            helo: "out.example.com".to_owned(),
            peer: "192.0.2.7".to_owned(),
            secure: true,
            pieces: Vec::new(),
            last: text.as_bytes().to_vec(),
        },
    }
}

fn mail(subject: &str) -> String {
    format!(
        "Return-Path: <forged@example.com>\r\nAuthentication-Results: mail.example.org;\r\n\tspf=pass\r\n\
         From: Lena <lena@example.com>\r\nSubject: {subject}\r\n\r\nWe leave at nine.\r\n"
    )
}

fn found(person: &str) -> Result<Vec<store::Found>> {
    let page = store::talks(person, &Wish::default(), None, 50)?;
    store::rows(person, &page.talks, true)
}

#[test]
fn a_mail_reaches_each_person_once() {
    app()
        .run(|| {
            let to = [
                "ada@example.org",
                "a.berg+boats@example.org",
                "ben@example.org",
            ];
            assert_eq!(receive(&handed(&to, &mail("Boat")))?.code, 250);
            let (ada, ben) = (found("1")?, found("2")?);
            assert_eq!((ada.len(), ben.len()), (1, 1));
            assert_eq!(ada[0].preview, "We leave at nine.");
            let raw = store::contents("1", &[ada[0].id])?;
            let text = acloud::blobs::get(&raw[0].blob)?.bytes()?;
            let text = String::from_utf8_lossy(&text).into_owned();
            assert!(text.starts_with(
                "Return-Path: <lena@example.com>\r\nReceived: from out.example.com ([192.0.2.7])"
            ));
            assert!(!text.contains("forged") && !text.contains("spf=pass"));
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_large_mail_is_put_together_from_its_pieces() {
    app()
        .run(|| {
            let whole = format!("{}{}", mail("Boat"), "0123456789\r\n".repeat(60_000));
            let bytes = whole.as_bytes();
            let mut receiving = handed(&["ada@example.org"], "");
            for piece in bytes[..600_000].chunks(262_144) {
                receiving.mail.pieces.push(store::keep_piece(piece)?.id);
            }
            receiving.mail.last = bytes[600_000..].to_vec();
            assert_eq!(receive(&receiving)?.code, 250);
            let found = found("1")?;
            let raw = store::contents("1", &[found[0].id])?;
            let text = acloud::blobs::get(&raw[0].blob)?.bytes()?;
            assert!(text.ends_with(&bytes[bytes.len() - 500_000..]));
            Ok(())
        })
        .unwrap();
}

#[test]
fn rules_act_before_anybody_sees_the_mail() {
    app()
        .run(|| {
            let plans = i64::from(store::create("1", "Plans")?.id);
            let rule = |look: &str, contains: &str, act: &str, target| NewRule {
                person: "1".to_owned(),
                look: look.to_owned(),
                contains: contains.to_owned(),
                act: act.to_owned(),
                target,
                enabled: true,
            };
            let rules = vec![
                rule("from", "LENA@", "move", Some(plans)),
                rule("subject", "boat", "read", None),
                rule("to", "nobody", "star", None),
            ];
            store::set_rules("1", rules)?;
            receive(&handed(&["ada@example.org"], &mail("Boat")))?;
            let found = found("1")?;
            assert_eq!(found[0].folders, [plans]);
            assert!(found[0].seen && !found[0].flagged);
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_loop_and_an_endless_head_are_refused() {
    app()
        .run(|| {
            let turned = "Received: by a.example\r\n".repeat(60);
            let looped = receive(&handed(
                &["ada@example.org"],
                &format!("{turned}\r\nHi\r\n"),
            ))?;
            assert_eq!(
                looped,
                Reply::new(554, "5.4.6 Too many Received headers, probably a mail loop")
            );
            let endless = "X-A: b\r\n".repeat(2_000);
            assert_eq!(receive(&handed(&["ada@example.org"], &endless))?.code, 554);
            assert_eq!(
                receive(&handed(&["eve@example.org"], &mail("Hi")))?.code,
                550
            );
            assert!(found("1")?.is_empty());
            Ok(())
        })
        .unwrap();
}
