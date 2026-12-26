use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::testing::TestApp;

use super::errands;
use super::tests::app;
use super::*;
use crate::abroad::{Fate, Load};
use crate::jobs::Reply as Away;
use crate::smtp::Handed;
use crate::store::{self, tables::Absence};

fn posted(to: &str) -> Result<i64> {
    let raw = format!(
        "From: <ada@example.org>\r\nTo: {to}\r\nBcc: <mia@example.net>\r\n\
         Message-ID: <boat@example.org>\r\nSubject: Boat\r\n\r\nHi\r\n"
    );
    let blob = blobs::store("message.eml", "message/rfc822", raw.as_bytes())?;
    let order = Order {
        key: to.to_owned(),
        answers: None,
        replaces: None,
        send_at: None,
        undo_seconds: 0,
    };
    Ok(send("1", "ada@example.org", blob, &order)?.id.into())
}

fn sent(app: &mut TestApp, to: &str) -> i64 {
    let id = app.run(|| posted(to)).unwrap();
    app.run(|| leave(id)).unwrap();
    id
}

fn next(app: &mut TestApp) -> Option<Load> {
    app.run(errands::next).unwrap()
}

fn settled(app: &mut TestApp, load: &Load, fates: &[Fate]) {
    app.run(|| errands::settle(load.errand, fates)).unwrap();
}

fn told(app: &mut TestApp, id: i64) -> Vec<(String, String)> {
    let parcel = app.run(|| Ok(parcels("1", &[id])?.remove(0))).unwrap();
    let people = parcel.people.0.into_iter();
    people.map(|one| (one.address, one.status)).collect()
}

fn row(address: &str, status: &str) -> (String, String) {
    (address.to_owned(), status.to_owned())
}

fn returned(app: &mut TestApp) -> Vec<String> {
    let text = "SELECT blob FROM letter WHERE person = '1' AND address LIKE 'mailer-daemon@%'";
    let read = || {
        let found = statement(text).rows::<(String,)>()?;
        found
            .iter()
            .map(|(blob,)| Ok(String::from_utf8_lossy(&blobs::get(blob)?.bytes()?).into_owned()))
            .collect()
    };
    app.run(read).unwrap()
}

fn never(reason: &str) -> Fate {
    Fate::Never(reason.to_owned())
}

fn later(reason: &str) -> Fate {
    Fate::Later(reason.to_owned())
}

#[test]
fn each_domain_is_one_errand_and_each_person_has_one_answer() {
    let mut app = app();
    let id = sent(
        &mut app,
        "<lena@example.com>, <gone@example.com>, <ben@example.org>",
    );
    let first = next(&mut app).unwrap();
    assert_eq!(first.domain, "example.com");
    assert_eq!(first.to, ["gone@example.com", "lena@example.com"]);
    let piece = app.run(|| errands::piece(first.errand, 0, 9000)).unwrap();
    assert_eq!(piece.len() as u64, first.size);
    assert!(!String::from_utf8(piece).unwrap().contains("Bcc"));
    let second = next(&mut app).unwrap();
    assert_eq!(
        (second.domain.as_str(), next(&mut app)),
        ("example.net", None)
    );

    settled(&mut app, &first, &[never("550 5.1.1 nobody"), Fate::Taken]);
    settled(&mut app, &second, &[later("451 4.7.1 later")]);
    settled(&mut app, &first, &[Fate::Taken, Fate::Taken]);
    let people = [
        row("ben@example.org", SENT),
        row("gone@example.com", FAILED),
        row("lena@example.com", SENT),
        row("mia@example.net", WAITING),
    ];
    assert_eq!(told(&mut app, id), people);
    let back = returned(&mut app);
    assert_eq!(back.len(), 1);
    assert!(
        back[0].contains("Subject: Not delivered: Boat"),
        "{}",
        back[0]
    );
    assert!(back[0].contains("In-Reply-To: <boat@example.org>"));
    assert!(back[0].contains("gone@example.com") && !back[0].contains("lena@"));
    let talks = "SELECT count(DISTINCT talk) FROM letter WHERE person = '1'";
    let talks = app.run(|| statement(talks).one::<(i64,)>()).unwrap();
    assert_eq!(talks, Some((1,)));
}

#[test]
fn a_later_is_tried_again_for_five_days_and_then_returned() {
    let mut app = app();
    let id = sent(&mut app, "<ben@example.org>");
    let mut pauses = Vec::new();
    for _ in 0..3 {
        let load = next(&mut app).unwrap();
        settled(&mut app, &load, &[later("the connection broke off")]);
        assert_eq!(next(&mut app), None);
        let wait =
            "SELECT cast(round(extract(epoch FROM next_at - now()) / 60) AS bigint) FROM errand";
        pauses.push(
            app.run(|| statement(wait).one::<(i64,)>())
                .unwrap()
                .unwrap()
                .0,
        );
        let due = "UPDATE errand SET next_at = now() - interval '1 second'";
        app.run(|| statement(due).execute()).unwrap();
    }
    assert_eq!(pauses, [5, 15, 30]);
    assert!(returned(&mut app).is_empty());
    let over = "UPDATE errand SET until = now() - interval '1 second'";
    app.run(|| statement(over).execute()).unwrap();
    let load = next(&mut app).unwrap();
    settled(&mut app, &load, &[later("the connection broke off")]);
    assert_eq!(told(&mut app, id)[1], row("mia@example.net", FAILED));
    assert!(returned(&mut app)[0].contains("for five days"));
    let left = app.run(|| statement("SELECT count(*) FROM errand").one::<(i64,)>());
    assert_eq!(left.unwrap(), Some((0,)));
}

#[test]
fn a_mail_program_reaches_outside_within_the_limit() {
    let mut app = app();
    let mail = Handed {
        from: "ada@example.org".to_owned(),
        to: vec!["Lena@example.com".to_owned(), "ben@example.org".to_owned()],
        last: b"From: <ada@example.org>\r\nSubject: Boat\r\n\r\nHi\r\n".to_vec(),
        ..Handed::default()
    };
    let reply = app.run(|| submit("1", &mail)).unwrap();
    assert_eq!(reply.code, 250);
    assert_eq!(next(&mut app).unwrap().to, ["Lena@example.com"]);
    let full = "UPDATE posted SET count = 2000";
    app.run(|| statement(full).execute()).unwrap();
    assert_eq!(app.run(|| submit("1", &mail)).unwrap().code, 550);
    let id = sent(&mut app, "<ben@example.org>");
    let parcel = app.run(|| Ok(parcels("1", &[id])?.remove(0))).unwrap();
    assert_eq!(
        (parcel.state.as_str(), parcel.error.as_str()),
        (FAILED, TOO_MANY)
    );
    assert_eq!(next(&mut app), None);
}

#[test]
fn an_absence_reply_goes_outside_and_never_comes_back() {
    let mut app = app();
    let away = Absence {
        enabled: true,
        text: "Back on Monday".to_owned(),
        ..Absence::default()
    };
    app.run(|| store::set_absence("1", &away)).unwrap();
    let answer = Away {
        person: "1".to_owned(),
        to: "lena@example.com".to_owned(),
        subject: "Boat".to_owned(),
        parent: None,
    };
    app.run(|| reply(&answer)).unwrap();
    let load = next(&mut app).unwrap();
    assert_eq!((load.sender.as_str(), load.to.len()), ("", 1));
    settled(&mut app, &load, &[never("550 5.1.1 nobody")]);
    assert!(returned(&mut app).is_empty());
}

#[test]
fn a_mail_that_is_late_is_told_once_after_a_day() {
    let mut app = app();
    let id = sent(&mut app, "<lena@example.com>");
    let due = "UPDATE errand SET next_at = now()";
    for turn in 1..=11 {
        app.run(|| statement(due).execute()).unwrap();
        while let Some(load) = next(&mut app) {
            let fates = vec![later("451 busy"); load.to.len()];
            settled(&mut app, &load, &fates);
        }
        let told = returned(&mut app);
        assert_eq!(told.len(), if turn < 9 { 0 } else { 2 }, "{turn}");
    }
    let notice = returned(&mut app).remove(0);
    assert!(notice.contains("Subject: Delayed: Boat"), "{notice}");
    assert!(notice.contains("goes on trying"), "{notice}");
    assert!(told(&mut app, id).contains(&row("lena@example.com", "waiting")));
}

fn is_there(app: &mut TestApp, blob: &str) -> bool {
    app.run(|| Ok(blobs::get(blob)?.bytes()?.len()))
        .is_ok_and(|size| size > 0)
}

#[test]
fn a_mail_keeps_its_file_while_a_folder_or_a_courier_needs_it() {
    let mut app = app();
    sent(&mut app, "<lena@example.com>");
    let sql = "SELECT DISTINCT blob FROM errand";
    let shared = app.run(|| statement(sql).one::<(String,)>()).unwrap();
    let (blob,) = shared.unwrap();
    let use_it = "UPDATE letter SET blob = $1 WHERE person = '1'";
    let shown = || statement(use_it).bind(blob.clone()).execute();
    app.run(shown).unwrap();
    let first = next(&mut app).unwrap();
    let second = next(&mut app).unwrap();
    settled(&mut app, &first, &vec![Fate::Taken; first.to.len()]);
    assert!(is_there(&mut app, &blob));
    let letters = "SELECT id FROM letter WHERE person = '1'";
    let clear = || {
        let all = statement(letters).rows::<(i64,)>()?;
        let all: Vec<i64> = all.into_iter().map(|(id,)| id).collect();
        store::remove(&store::Turn::take("1")?, &all)
    };
    app.run(clear).unwrap();
    assert!(is_there(&mut app, &blob));
    settled(&mut app, &second, &vec![Fate::Taken; second.to.len()]);
    assert!(!is_there(&mut app, &blob));
}
