use crate::common::*;
use acloud::http::Method;
use acloud::notifications::Notification;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const CARA: &str = "cara@outside.example";
const DAN: &str = "dan@outside.example";
const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const NINE: i64 = 1_803_974_400;

impl World {
    fn gathering(&mut self, guests: &[&str], may_see: bool) {
        let own = self.own();
        let mut wanted = with_guests(self, "Planning", guests);
        wanted["guestsMaySee"] = json!(may_see);
        wanted["location"] = json!("Room 4");
        self.create(&own, wanted, json!([]));
        self.app.stand_ins().notifications.clear();
        self.sent();
    }

    fn writes(&mut self, who: (&str, &str), text: &str) -> Answer {
        self.act(who);
        let copy = self.events(MARCH, APRIL)[0].clone();
        let input = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "start": NINE, "text": text});
        self.visit(Method::Post, "/events/message", &input)
    }

    fn messages(&mut self) -> Vec<(Vec<String>, Notification)> {
        std::mem::take(&mut self.app.stand_ins().notifications)
    }

    fn letters_since(&mut self, before: usize) -> Vec<(Vec<String>, String, String)> {
        let mut stand_ins = self.app.stand_ins();
        stand_ins.mail.send_waiting();
        let all = stand_ins.mail.sent();
        let new = all.iter().skip(before).map(|draft| {
            let to = draft.recipients.iter().map(|one| one.address.clone());
            (to.collect(), draft.subject.clone(), draft.text.clone())
        });
        new.collect()
    }
}

fn missed(answer: &Answer) -> Value {
    match answer {
        Answer::Data(found) => acloud::serde_json::from_str(found).unwrap(),
        _ => panic!("no answer"),
    }
}

#[test]
fn people_here_get_a_notice_and_guests_from_outside_a_mail() {
    let mut w = World::new();
    w.gathering(&[BEN.0, CARA, DAN], true);
    let before = w.app.stand_ins().mail.sent().len();

    let answer = w.writes(ANNA, "  Bring the plans ");

    assert_eq!(missed(&answer), json!([]));
    let told = w.messages();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].0, [BEN.0]);
    let text = told[0].1.arguments.iter().find(|(name, _)| name == "text");
    assert_eq!(text.unwrap().1, "Bring the plans");
    assert!(told[0].1.path.ends_with(&format!("at={NINE}")));
    let letters = w.letters_since(before);
    assert_eq!(letters.len(), 1);
    assert_eq!(letters[0].0, [CARA, DAN]);
    assert_eq!(letters[0].1, "Planning");
    let body = &letters[0].2;
    assert!(
        body.contains("Bring the plans\n\nPlanning\nTuesday, March 2, 2027, 9:00"),
        "{body}"
    );
    assert!(body.contains("Room 4"));
}

#[test]
fn guests_who_do_not_see_each_other_get_a_mail_each() {
    let mut w = World::new();
    w.gathering(&[CARA, DAN], false);
    let before = w.app.stand_ins().mail.sent().len();

    w.writes(ANNA, "Bring the plans");

    let letters = w.letters_since(before);
    let to: Vec<_> = letters.into_iter().map(|(to, ..)| to).collect();
    assert_eq!(to, [[CARA], [DAN]]);
}

#[test]
fn a_guest_writes_to_those_they_see_and_to_the_organizer() {
    for (may_see, expected) in [(true, vec!["anna", "mia"]), (false, vec!["anna"])] {
        let mut w = World::new();
        w.gathering(&[BEN.0, MIA.0], may_see);

        w.writes(BEN, "I am ten minutes late");

        let mut heard: Vec<String> = w.messages().into_iter().flat_map(|(to, _)| to).collect();
        heard.sort();
        assert_eq!(heard, expected, "{may_see}");
    }
}

#[test]
fn an_empty_or_long_message_or_a_foreign_event_is_refused() {
    let mut w = World::new();
    w.gathering(&[BEN.0], true);
    for text in ["  ", &"a".repeat(201)] {
        assert!(!matches!(w.writes(ANNA, text), Answer::Data(_)));
    }
    let own = w.own();
    w.share(&own, "edit");
    let uid = w.events(MARCH, APRIL)[0]["uid"].clone();
    w.act(MIA);
    let input = json!({"calendarId": own, "uid": uid, "start": NINE, "text": "Hello"});
    let answer = w.visit(Method::Post, "/events/message", &input);
    assert!(!matches!(answer, Answer::Data(_)));
    assert!(w.messages().is_empty());
}
