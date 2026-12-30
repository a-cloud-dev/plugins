use acloud::blobs;
use acloud::host::SettingValue;
use acloud::prelude::*;
use acloud::testing::TestApp;

use super::*;
use crate::smtp::{Handed, Reply};
use crate::store::{
    self, Wish,
    tables::{Absence, Address, NewAddress, NewRule},
};

pub fn app() -> TestApp {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).unwrap();
    app.set_setting("domains", SettingValue::Text("example.org".to_owned()));
    app.run(|| {
        for (local, person) in [("ada", "1"), ("a.berg", "1"), ("ben", "2")] {
            Address::insert(NewAddress {
                domain: "example.org".to_owned(),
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
            proof: None,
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
    store::rows(person, &store::of_talks(person, &page.talks)?)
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

fn away(text: &str) -> Absence {
    Absence {
        enabled: true,
        text: text.to_owned(),
        ..Absence::default()
    }
}

fn write_to_ada(app: &mut TestApp, from: &str, extra: &str) {
    let raw = format!("{extra}From: <{from}>\r\nMessage-ID: <1@x>\r\nSubject: Boat\r\n\r\nHi\r\n");
    let mut receiving = handed(&["ada@example.org"], &raw);
    receiving.mail.from = from.to_owned();
    app.run(|| receive(&receiving)).unwrap();
    app.run_jobs().unwrap();
}

#[test]
fn an_absence_answers_each_person_once_and_never_a_machine() {
    let mut app = app();
    app.run(|| store::set_absence("1", &away("Back on Monday.")))
        .unwrap();
    write_to_ada(
        &mut app,
        "ben@example.org",
        "List-Id: <boats.example.org>\r\n",
    );
    write_to_ada(
        &mut app,
        "ben@example.org",
        "Auto-Submitted: auto-replied\r\n",
    );
    write_to_ada(&mut app, "", "");
    write_to_ada(&mut app, "noreply@example.org", "");
    assert!(app.run(|| found("2")).unwrap().is_empty());

    write_to_ada(&mut app, "ben@example.org", "");
    write_to_ada(&mut app, "ben@example.org", "");

    let answers = app.run(|| found("2")).unwrap();
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].subject, "Automatic reply / Automatische Antwort");
    assert_eq!(answers[0].preview, "Back on Monday.");
    let shape = app
        .run(|| store::contents("2", &[answers[0].id]))
        .unwrap()
        .remove(0)
        .shape;
    let envelope = shape.envelope.unwrap();
    assert!(envelope.is_automatic);
    assert_eq!(envelope.answers.as_deref(), Some("1@x"));
}

#[test]
fn an_absence_quotes_the_subject_only_to_people_one_wrote_to() {
    let mut app = app();
    app.run(|| store::set_absence("1", &away("Back on Monday.")))
        .unwrap();
    write_to(&mut app, "ben@example.org");
    write_to_ada(&mut app, "ben@example.org", "");
    let answers = app.run(|| found("2")).unwrap();
    assert!(answers.iter().any(|one| one.subject == "Re: Boat"));
}

#[test]
fn an_absence_that_is_over_stays_silent() {
    let mut app = app();
    let over = Absence {
        end: Some(Timestamp::from_unix_seconds(1)),
        ..away("Gone")
    };
    app.run(|| store::set_absence("1", &over)).unwrap();
    write_to_ada(&mut app, "ben@example.org", "");
    assert!(app.run(|| found("2")).unwrap().is_empty());
}

#[test]
fn an_absence_may_answer_only_people_one_wrote_to() {
    let mut app = app();
    let shy = Absence {
        known: true,
        ..away("Back on Monday.")
    };
    app.run(|| store::set_absence("1", &shy)).unwrap();
    write_to_ada(&mut app, "ben@example.org", "");
    assert!(app.run(|| found("2")).unwrap().is_empty());

    write_to(&mut app, "xben@example.org");
    write_to_ada(&mut app, "ben@example.org", "");
    assert!(app.run(|| found("2")).unwrap().is_empty());

    write_to(&mut app, "Ben@example.org");
    write_to_ada(&mut app, "ben@example.org", "");
    assert_eq!(app.run(|| found("2")).unwrap().len(), 2);
}

fn write_to(app: &mut TestApp, to: &str) {
    let raw = format!("From: <ada@example.org>\r\nTo: <{to}>\r\nSubject: Boat\r\n\r\nHi\r\n");
    let send = || {
        let blob = blobs::store("message.eml", "message/rfc822", raw.as_bytes())?;
        send("1", "ada@example.org", blob, &order(to))
    };
    let sent = app.run(send).unwrap();
    app.run(|| leave(sent.id.into())).unwrap();
}

fn order(key: &str) -> Order {
    Order {
        key: key.to_owned(),
        answers: None,
        replaces: None,
        send_at: None,
        undo_seconds: 0,
    }
}

fn posted(key: &str) -> Result<i64> {
    let raw = "From: <ada@example.org>\r\nTo: <ben@example.org>, <lena@example.com>\r\n\
               Bcc: <ben+boats@example.org>\r\nSubject: Boat\r\n\r\nHi\r\n";
    let blob = blobs::store("message.eml", "message/rfc822", raw.as_bytes())?;
    Ok(send("1", "ada@example.org", blob, &order(key))?.id.into())
}

#[test]
fn a_mail_goes_to_people_here_without_its_hidden_receivers() {
    let mut app = app();
    let id = app.run(|| posted("a")).unwrap();
    assert_eq!(app.run(|| posted("a")).unwrap(), id);
    app.run_jobs().unwrap();
    app.run(|| leave(id)).unwrap();

    let got = app.run(|| found("2")).unwrap();
    assert_eq!(got.len(), 1);
    let read = |app: &mut TestApp, person: &str, letter: i64| {
        let work = || {
            let content = store::contents(person, &[letter])?.remove(0);
            blobs::get(&content.blob)?.read(0, 4000)
        };
        String::from_utf8(app.run(work).unwrap()).unwrap()
    };
    assert!(!read(&mut app, "2", got[0].id).contains("Bcc"));
    let own = app.run(|| found("1")).unwrap();
    assert!(read(&mut app, "1", own[0].id).contains("Bcc"));
    let (parcel, sent) = app
        .run(|| {
            let sent = store::of_kind("1", store::SENT)?.id;
            Ok((parcels("1", &[id])?.remove(0), sent))
        })
        .unwrap();
    assert_eq!((own[0].draft, &own[0].folders), (false, &vec![sent.into()]));
    let states: Vec<&str> = parcel
        .people
        .0
        .iter()
        .map(|one| one.status.as_str())
        .collect();
    assert_eq!(states, [SENT, SENT, WAITING]);
    assert_eq!((parcel.state.as_str(), parcel.error.as_str()), (SENT, ""));
    let late = app.run(|| cancel("1", id)).unwrap_err();
    assert_eq!(late.kind(), acloud::ErrorKind::Conflict);
    let other = app.run(|| cancel("2", id)).unwrap_err();
    assert_eq!(other.kind(), acloud::ErrorKind::NotFound);
}
