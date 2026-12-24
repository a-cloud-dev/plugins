use crate::common::*;
use crate::invited::{Ask, CARA, FIRST, file};
use acloud::serde_json::json;
use calendar::api::dates::{self, Reply};

fn unproven(file: &str) -> String {
    file.split_inclusive("\r\n")
        .filter(|line| !line.starts_with("X-ACLOUD-PROOF"))
        .collect()
}

const BY_MAIL: &str = "anna.berg@post.example";

#[test]
fn an_invitation_to_an_address_that_mail_gave_is_answered() {
    let mut w = World::new();
    let text = file(&FIRST).replace("anna@example.org", BY_MAIL);
    assert!(!w.invitation(&text).unwrap().is_guest);
    assert!(w.respond(&text, Reply::Yes).is_err());

    let given = vec![BY_MAIL.to_uppercase()];
    w.app.run(|| dates::reached_at(given)).unwrap();
    assert!(w.invitation(&text).unwrap().is_guest);
    w.respond(&text, Reply::Yes).unwrap();

    let sent = w.sent();
    assert_eq!(sent[0].to, [CARA]);
    let answer = format!("PARTSTAT=ACCEPTED:mailto:{BY_MAIL}");
    assert!(sent[0].file.contains(&answer), "{}", sent[0].file);
    assert!(matches!(
        w.invitation(&text).unwrap().answer,
        Some(Reply::Yes)
    ));
    let moved = file(&Ask {
        sequence: 1,
        start: "20270302T110000",
        ..FIRST
    });
    assert!(w.arrives(CARA, &moved.replace("anna@example.org", BY_MAIL)));
    w.act(BEN);
    assert!(!w.invitation(&text).unwrap().is_guest);
}

#[test]
fn an_answer_from_an_address_that_mail_gave_reaches_the_organizer() {
    const BENS: &str = "ben.holt@post.example";
    let mut w = World::new();
    let own = w.own();
    let meeting = with_guests(&mut w, "Planning", &[BENS]);
    w.create(&own, meeting, json!([]));
    let invitation = w.sent().remove(0).file;

    w.act(BEN);
    let given = vec![BENS.to_owned()];
    w.app.run(|| dates::reached_at(given)).unwrap();
    let organizer = "anna@example.org".to_owned();
    w.app
        .run(|| dates::respond_to(invitation, organizer, Reply::Yes))
        .unwrap();
    let answer = w.sent().remove(0);
    assert_eq!(answer.to, ["anna@example.org"]);

    w.act(ANNA);
    assert!(!w.arrives("ben@example.org", &unproven(&answer.file)));
    assert!(w.arrives("ben@example.org", &answer.file));
    assert_eq!(
        w.mine()["participants"][BENS]["participationStatus"],
        "accepted"
    );
}
