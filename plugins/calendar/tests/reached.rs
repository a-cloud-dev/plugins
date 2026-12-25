use crate::common::*;
use crate::invited::{Ask, CARA, FIRST, file};
use acloud::http::Method;
use acloud::serde_json::{Value, json};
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

const BENS: &str = "ben.holt@post.example";

impl World {
    fn reached_by(&mut self, who: (&str, &str), address: &str) {
        self.act(who);
        let given = vec![address.to_owned()];
        self.app.run(|| dates::reached_at(given)).unwrap();
    }

    fn anna_confirms(&mut self) {
        self.app
            .stand_ins()
            .confirm_address(ANNA.0, "anna@example.org");
    }

    fn without_mail(&mut self) {
        self.app.stand_ins().mail.is_off = true;
    }

    fn all_answers(&mut self, address: &str) -> Vec<Value> {
        let all = [ANNA, BEN].map(|who| {
            self.act(who);
            self.mine()["participants"][address]["participationStatus"].clone()
        });
        all.to_vec()
    }
}

fn mailed_by_anna(event: &Value) -> String {
    let uid = event["uid"].as_str().unwrap();
    file(&FIRST)
        .replace("theirs-1", uid)
        .replace(CARA, "anna@example.org")
        .replace(
            "RSVP=TRUE:mailto:anna@example.org",
            &format!("RSVP=TRUE:mailto:{BENS}"),
        )
}
#[test]
fn an_answer_from_an_address_that_mail_gave_reaches_the_organizer() {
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

#[test]
fn without_a_mail_server_whoever_asks_gets_the_answer_to_send() {
    let mut w = World::new();
    w.anna_confirms();
    w.without_mail();
    w.reached_by(ANNA, "anna@mail.example");
    w.act(ANNA);
    let invitation = file(&FIRST).replace("anna@example.org", "anna@mail.example");
    let organizer = w.invitation(&invitation).unwrap().address;

    let refused = w.respond(&invitation, Reply::Yes).unwrap_err();
    assert_eq!(refused.message(), "there is no mailbox to answer from");
    let asked = (invitation.clone(), organizer.clone());
    let letter = w.app.run(|| dates::answer(asked.0, asked.1, Reply::Yes));
    let letter = letter.unwrap().unwrap();
    assert_eq!(
        (letter.from.as_str(), &letter.to),
        ("anna@mail.example", &organizer)
    );
    assert!(
        letter.subject.contains("Yes") || letter.subject.contains("Accepted"),
        "{}",
        letter.subject
    );
    for part in [
        "METHOD:REPLY",
        "PARTSTAT=ACCEPTED",
        "UID:theirs-1",
        "mailto:anna@mail.example",
    ] {
        assert!(
            letter.calendar.replace("\r\n ", "").contains(part),
            "{part}: {}",
            letter.calendar
        );
    }
    assert!(w.sent().is_empty());
    let held = w.mine()["participants"].clone();
    assert_eq!(held["anna"]["participationStatus"], "accepted", "{held}");
}

#[test]
fn people_here_invite_and_answer_each_other_without_a_mail_server() {
    let mut w = World::new();
    w.anna_confirms();
    w.without_mail();
    w.reached_by(BEN, BENS);
    w.act(ANNA);
    let own = w.own();
    let meeting = with_guests(&mut w, "Planning", &[BENS]);
    let input = json!({"calendarId": own, "fields": meeting, "recurrenceRules": []});
    let made = w.call(Method::Post, "/events", &input);
    assert_eq!(made["notNotified"], json!([]));
    let made = made["changes"][0]["after"].clone();
    assert_eq!(made["participants"][BENS]["isHere"], true);

    let text = mailed_by_anna(&made);
    w.act(BEN);
    assert_eq!(w.mine()["title"], "Planning");
    assert!(w.invitation(&text).unwrap().is_guest);
    w.respond(&text, Reply::Yes).unwrap();
    assert_eq!(w.all_answers(BENS), ["accepted", "accepted"]);
    w.act(BEN);
    let shown = w.invitation(&text).unwrap();
    assert!(matches!(shown.answer, Some(Reply::Yes)));
    w.respond(&text, Reply::No).unwrap();
    assert_eq!(w.all_answers(BENS), ["declined", "declined"]);

    w.act(ANNA);
    let made = w.mine();
    w.change(&made, "all", None, json!({"title": "Plans"}));
    w.act(BEN);
    assert_eq!(w.mine()["title"], "Plans");
    assert!(w.sent().is_empty());
}

#[test]
fn an_address_that_two_people_claim_belongs_to_nobody() {
    let mut w = World::new();
    w.reached_by(BEN, BENS);
    w.reached_by(MIA, BENS);
    w.act(ANNA);
    let own = w.own();
    let meeting = with_guests(&mut w, "Planning", &[BENS]);
    w.create(&own, meeting, json!([]));
    assert_eq!(w.sent().len(), 1);
    for who in [BEN, MIA] {
        w.act(who);
        assert!(w.events(1_803_859_200, 1_806_537_600).is_empty());
    }
}

#[test]
fn an_invitation_answered_by_mail_goes_on_directly_once_the_address_is_known() {
    let mut w = World::new();
    w.anna_confirms();
    let own = w.own();
    let meeting = with_guests(&mut w, "Planning", &[BENS]);
    let made = w.create(&own, meeting, json!([]));
    let invitation = w.sent().remove(0).file;
    w.reached_by(BEN, BENS);
    w.respond(&invitation, Reply::Maybe).unwrap();
    assert!(w.sent().is_empty());
    assert_eq!(w.all_answers(BENS)[0], "tentative");

    w.act(ANNA);
    let made = json!({"calendarId": made["calendarId"], "uid": made["uid"], "sequence": w.mine()["sequence"]});
    w.change(&made, "all", None, json!({"title": "Plans"}));
    assert!(w.sent().is_empty());
    w.act(BEN);
    assert_eq!(w.mine()["title"], "Plans");
}

#[test]
fn an_organizer_here_whose_event_lies_elsewhere_is_answered_by_mail() {
    let mut w = World::new();
    w.anna_confirms();
    w.reached_by(BEN, BENS);
    let text = mailed_by_anna(&json!({"uid": "elsewhere"}));
    w.respond(&text, Reply::Yes).unwrap();
    assert_eq!(w.sent()[0].to, ["anna@example.org"]);
    let copy = w.mine();
    let input = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": "declined"});
    w.call(Method::Post, "/events/answer", &input);
    assert_eq!(w.sent()[0].to, ["anna@example.org"]);

    w.without_mail();
    assert!(w.respond(&text, Reply::Maybe).is_err());
}

#[test]
fn a_written_address_finds_the_person_it_belongs_to() {
    let mut w = World::new();
    w.reached_by(BEN, BENS);
    w.act(ANNA);
    let found = w.read(&format!("/guests?q={BENS}"));
    assert_eq!(found[0]["kind"], "user");
    assert_eq!(
        (&found[0]["id"], &found[0]["name"]),
        (&json!("ben"), &json!("Ben Holt"))
    );
    assert_eq!(found.as_array().unwrap().len(), 1);
}
