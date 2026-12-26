use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

impl World {
    fn invite(&mut self, guests: &[&str], more: Value) -> Value {
        let own = self.own();
        let mut wanted = with_guests(self, "Planning", guests);
        for (name, value) in more.as_object().unwrap() {
            wanted[name] = value.clone();
        }
        self.create(&own, wanted, json!([]))
    }

    fn copy_of(&mut self, who: (&str, &str)) -> Option<Value> {
        self.act(who);
        self.events(MARCH, APRIL).first().cloned()
    }

    fn pass_on(&mut self, who: (&str, &str), guests: &[&str]) -> Answer {
        let copy = self.copy_of(who).unwrap();
        let input = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "guests": guests});
        self.visit(Method::Post, "/events/forward", &input)
    }

    fn kinds_told(&mut self) -> Vec<String> {
        let told = std::mem::take(&mut self.app.stand_ins().notifications);
        let one = |(people, what): (Vec<String>, acloud::notifications::Notification)| {
            format!("{} {}", people.join(","), what.kind)
        };
        told.into_iter().map(one).collect()
    }
}

fn names(event: &Value) -> Vec<String> {
    let all = event["participants"].as_object().unwrap();
    all.keys().cloned().collect()
}

#[test]
fn a_guest_passes_an_invitation_on_and_the_organizer_hears_of_it() {
    let mut w = World::new();
    w.invite(&[BEN.0], json!({}));
    w.kinds_told();

    assert!(matches!(w.pass_on(BEN, &[MIA.0]), Answer::Done));

    let mut heard = w.kinds_told();
    heard.sort();
    assert_eq!(heard, ["anna forwarded", "mia invited"]);
    for who in [ANNA, BEN, MIA] {
        let copy = w.copy_of(who).unwrap();
        assert_eq!(names(&copy), ["anna", "ben", "mia"], "{}", who.0);
    }
    assert!(matches!(w.pass_on(BEN, &[MIA.0]), Answer::Done));
    assert!(w.kinds_told().is_empty(), "she is invited already");

    let copy = w.copy_of(MIA).unwrap();
    let said = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": "accepted"});
    w.call(Method::Post, "/events/answer", &said);
    let mine = w.copy_of(ANNA).unwrap();
    assert_eq!(
        mine["participants"][MIA.0]["participationStatus"],
        "accepted"
    );
}

#[test]
fn nobody_passes_on_what_the_organizer_keeps_or_what_is_not_theirs() {
    let mut w = World::new();
    let made = w.invite(&[BEN.0], json!({"guestsMayInvite": false}));
    assert_eq!(w.copy_of(BEN).unwrap()["guestsMayInvite"], false);
    assert!(!matches!(w.pass_on(BEN, &[MIA.0]), Answer::Done));
    assert!(w.copy_of(MIA).is_none());

    w.act(ANNA);
    let own = w.own();
    w.change(&made, "all", None, json!({"guestsMayInvite": true}));
    w.share_with(MIA.0, &own, "edit");
    w.act(MIA);
    let input = json!({"calendarId": own, "uid": made["uid"], "guests": [MIA.0]});
    let answer = w.visit(Method::Post, "/events/forward", &input);
    assert!(!matches!(answer, Answer::Done), "only a guest may");
    assert!(!matches!(w.pass_on(ANNA, &[MIA.0]), Answer::Done));
    assert!(!matches!(w.pass_on(BEN, &["nobody"]), Answer::Done));
    assert!(!matches!(w.pass_on(BEN, &[]), Answer::Done));
    assert!(matches!(w.pass_on(BEN, &[MIA.0]), Answer::Done));
}

#[test]
fn a_hidden_list_of_guests_shows_each_only_the_organizer_and_themselves() {
    const CARA: &str = "cara@outside.example";
    const DAN: &str = "dan@outside.example";
    let mut w = World::new();
    let made = w.invite(&[BEN.0, MIA.0, CARA, DAN], json!({"guestsMaySee": false}));
    let mails: Vec<String> = w.sent().into_iter().map(|mail| mail.file).collect();
    assert_eq!(mails.len(), 2);
    for mail in &mails {
        assert!(mail.contains(CARA) != mail.contains(DAN), "{mail}");
    }
    assert_eq!(names(&w.copy_of(BEN).unwrap()), ["anna", "ben"]);
    assert_eq!(names(&w.copy_of(MIA).unwrap()), ["anna", "mia"]);
    assert_eq!(names(&w.copy_of(ANNA).unwrap()).len(), 5);

    w.act(ANNA);
    w.change(&made, "all", None, json!({"guestsMaySee": true}));
    assert_eq!(names(&w.copy_of(BEN).unwrap()).len(), 5);
}

#[test]
fn a_made_up_copy_of_an_event_opens_no_door() {
    let mut w = World::new();
    let made = w.invite(&[BEN.0], json!({}));
    let uid = made["uid"].as_str().unwrap();
    let copy = [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//probe//EN",
        "BEGIN:VEVENT",
        &format!("UID:{uid}"),
        "DTSTAMP:20270301T080000Z",
        "DTSTART:20270304T100000Z",
        "DTEND:20270304T110000Z",
        "SUMMARY:Mine as well",
        "ORGANIZER:principal:principals/users/anna",
        "ATTENDEE:principal:principals/users/anna",
        "ATTENDEE:principal:principals/users/mia",
        "END:VEVENT",
        "END:VCALENDAR",
        "",
    ];
    w.act(MIA);
    let place = "/remote.php/dav/calendars/mia/personal/probe.ics";
    let kind = [("content-type", "text/calendar")];
    let reply = w.dav("PUT", place, &kind, &copy.join("\r\n"));
    assert_eq!(reply.status, 201);
    assert!(!matches!(w.pass_on(MIA, &[MIA.0]), Answer::Done));
    assert_eq!(names(&w.copy_of(ANNA).unwrap()), ["anna", "ben"]);
}
