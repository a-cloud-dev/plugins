use crate::common::*;
use acloud::Subject;
use acloud::events::platform;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const CARA: &str = "cara@outside.example";
const DAN: &str = "dan@outside.example";
const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;

fn meeting(w: &mut World, guests: &[&str], rules: Value) -> Value {
    let own = w.own();
    let meeting = with_guests(w, "Planning", guests);
    w.create(&own, meeting, rules)
}

impl World {
    fn replies(&mut self, from: &str, file: &str) {
        let subject = "Accepted: Planning";
        let mail = |w: &mut Self| w.app.stand_ins().mail.receive(ANNA.0, from, subject, "Yes");
        let id = mail(self);
        self.app.stand_ins().add_mail_attachment(
            ANNA.0,
            &id,
            "invite.ics",
            "text/calendar",
            file.as_bytes(),
        );
        self.call(Method::Post, "/answers", &json!({}));
    }

    fn status_of(&mut self, guest: &str) -> Value {
        self.events(MARCH, APRIL)[0]["participants"][guest]["participationStatus"].clone()
    }
}

fn reply(event: &Value, guest: &str, status: &str, more: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Other//EN\r\nMETHOD:REPLY\r\nBEGIN:VEVENT\r\nUID:{}\r\nSEQUENCE:0\r\n{more}ORGANIZER:mailto:anna@example.org\r\nATTENDEE;PARTSTAT={status}:mailto:{guest}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
        event["uid"].as_str().unwrap()
    )
}

const START: &str = "DTSTART:20270302T080000Z\r\n";

#[test]
fn a_guest_from_outside_is_invited_by_mail() {
    let mut w = World::new();
    let mut wanted = with_guests(&mut w, "Planning", &[CARA, DAN]);
    wanted["location"] = json!("Room 4");
    wanted["color"] = json!("#112233");
    wanted["alerts"] = json!([{"minutesBefore": 10}]);
    let own = w.own();
    let input = json!({"calendarId": own, "fields": wanted, "recurrenceRules": []});
    let made = w.call(Method::Post, "/events", &input);

    assert_eq!(made["notNotified"], json!([]));
    let sent = w.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!([&sent[0].to[..], &sent[1].to[..]], [[CARA], [DAN]]);
    assert_eq!(sent[0].subject, "Invitation: Planning");
    for part in [
        "Anna Berg (anna@example.org) invites you to this event.",
        "Planning",
        "Tuesday, March 2, 2027, 9:00 – 10:00 (Europe/Berlin)",
        "Room 4",
    ] {
        assert!(sent[0].text.contains(part), "{}", sent[0].text);
    }
    let file = &sent[0].file;
    for line in [
        "METHOD:REQUEST",
        "ORGANIZER;CN=Anna Berg:mailto:anna@example.org",
        "BEGIN:VTIMEZONE",
        "PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:cara@outside.example",
    ] {
        assert!(file.contains(line), "{file}");
    }
    let file = &file.replace("X-ACLOUD-PROOF", "");
    for own in ["VALARM", "COLOR", "X-ACLOUD", "principal:", "SCHEDULE"] {
        assert!(!file.contains(own), "{own} in {file}");
    }
}

#[test]
fn guests_hear_of_what_changes_for_them_and_of_nothing_else() {
    let mut w = World::new();
    let made = meeting(&mut w, &[CARA], json!([]));
    w.sent();

    let made = w.change(
        &made,
        "all",
        None,
        json!({"alerts": [{"minutesBefore": 5}], "color": "#445566"}),
    );
    assert!(w.sent().is_empty());

    let made = made["changes"][0]["after"].clone();
    let made = w.change(&made, "all", None, json!({"start": "2027-03-02T11:00:00"}));
    let sent = w.sent();
    assert_eq!(sent[0].subject, "Changed: Planning");
    assert!(sent[0].file.contains("T110000"));

    let made = made["changes"][0]["after"].clone();
    let mut people = made["participants"].clone();
    people[DAN] = person("Dan", DAN, "attendee");
    let made = w.change(&made, "all", None, json!({"participants": people}));
    let sent = w.sent();
    assert_eq!(
        (sent.len(), sent[0].to.as_slice()),
        (1, [DAN.to_owned()].as_slice())
    );

    let made = made["changes"][0]["after"].clone();
    let mut people = made["participants"].clone();
    people.as_object_mut().unwrap().remove(CARA);
    w.change(&made, "all", None, json!({"participants": people}));
    let sent = w.sent();
    assert_eq!(
        (sent.len(), sent[0].to.as_slice()),
        (1, [CARA.to_owned()].as_slice())
    );
    assert!(sent[0].file.contains("METHOD:CANCEL") && sent[0].file.contains("STATUS:CANCELLED"));
    assert!(!sent[0].file.contains(DAN));
}

#[test]
fn undo_calls_the_mail_back_while_it_waits_and_cancels_it_afterwards() {
    let mut w = World::new();
    let own = w.own();
    let fields = with_guests(&mut w, "Planning", &[CARA]);
    let input = json!({"calendarId": own, "fields": fields, "recurrenceRules": []});

    let made = w.call(Method::Post, "/events", &input);
    assert!(matches!(w.undo(&made), Answer::Data(_)));
    assert!(w.sent().is_empty());

    let made = w.call(Method::Post, "/events", &input);
    assert_eq!(w.sent().len(), 1);
    let Answer::Data(undone) = w.undo(&made) else {
        panic!("not undone");
    };
    let cancelled = w.sent();
    assert!(cancelled[0].file.contains("METHOD:CANCEL\r\n"));
    assert!(cancelled[0].file.contains("SEQUENCE:1\r\n"));

    let undone: Value = acloud::serde_json::from_str(&undone).unwrap();
    assert!(matches!(w.undo(&undone), Answer::Data(_)));
    let again = w.sent();
    assert!(again[0].file.contains("METHOD:REQUEST\r\n"));
    assert!(again[0].file.contains("SEQUENCE:2\r\n"));
}

#[test]
fn an_answer_by_mail_is_entered_without_another_mail() {
    let mut w = World::new();
    let made = meeting(&mut w, &[CARA], json!([]));
    w.sent();
    w.call(Method::Post, "/answers", &json!({}));

    w.replies(CARA, &reply(&made, CARA, "ACCEPTED", START));
    assert_eq!(w.status_of(CARA), "accepted");
    w.replies(CARA, &reply(&made, CARA, "DECLINED", START));
    assert_eq!(w.status_of(CARA), "declined");
    assert!(w.sent().is_empty());
}

#[test]
fn an_answer_counts_only_from_the_guest_and_only_for_the_time_it_was_given_for() {
    let mut w = World::new();
    let made = meeting(&mut w, &[CARA], json!([]));
    w.call(Method::Post, "/answers", &json!({}));

    w.replies(DAN, &reply(&made, CARA, "ACCEPTED", START));
    w.replies(DAN, &reply(&made, DAN, "ACCEPTED", START));
    let other = "DTSTART:20270302T100000Z\r\n";
    w.replies(CARA, &reply(&made, CARA, "ACCEPTED", other));
    let request = reply(&made, CARA, "ACCEPTED", START).replace("REPLY", "REQUEST");
    w.replies(CARA, &request);

    assert_eq!(w.status_of(CARA), "needs-action");
    let people = w.events(MARCH, APRIL)[0]["participants"].clone();
    assert_eq!(people.as_object().unwrap().len(), 2);
}

#[test]
fn a_guest_answers_for_one_date_of_a_series() {
    let mut w = World::new();
    let made = meeting(&mut w, &[CARA], daily(3));
    w.call(Method::Post, "/answers", &json!({}));

    let second = "RECURRENCE-ID:20270303T080000Z\r\nDTSTART:20270303T080000Z\r\n";
    w.replies(CARA, &reply(&made, CARA, "DECLINED", second));
    let never = "RECURRENCE-ID:20270320T080000Z\r\nDTSTART:20270320T080000Z\r\n";
    w.replies(CARA, &reply(&made, CARA, "DECLINED", never));

    let series = w.events(MARCH, APRIL)[0].clone();
    assert_eq!(
        series["participants"][CARA]["participationStatus"],
        "needs-action"
    );
    let own = series["recurrenceOverrides"].as_object().unwrap();
    assert_eq!(own.len(), 1);
    let day = &own["2027-03-03T09:00:00"]["participants"][CARA];
    assert_eq!(day["participationStatus"], "declined");
}

#[test]
fn whoever_is_invited_to_one_date_sees_only_that_date() {
    let mut w = World::new();
    let made = meeting(&mut w, &[CARA], daily(3));
    w.sent();
    let mut people = made["participants"].clone();
    people[DAN] = person("Dan", DAN, "attendee");
    people.as_object_mut().unwrap().remove(CARA);

    w.change(
        &made,
        "this",
        Some("2027-03-03T09:00:00"),
        json!({"participants": people}),
    );

    let sent = w.sent();
    let of = |who: &str| sent.iter().find(|one| one.to == [who]).unwrap();
    assert_eq!(sent.len(), 2);
    assert!(!of(DAN).file.contains("RRULE:FREQ=DAILY"));
    assert!(of(DAN).file.contains("RECURRENCE-ID"));
    assert!(
        of(CARA)
            .file
            .contains("EXDATE;TZID=Europe/Berlin:20270303T090000")
    );
    assert!(!of(CARA).file.contains("RECURRENCE-ID"));
}

#[test]
fn whoever_is_not_the_organizer_sends_nothing_and_is_told_so() {
    let mut w = World::new();
    let made = meeting(&mut w, &[CARA], json!([]));
    let own = w.own();
    w.sent();
    w.share(&own, "edit");
    w.act(BEN);

    let changed = w.change(&made, "all", None, json!({"title": "Taken over"}));

    assert_eq!(changed["notNotified"], json!([CARA]));
    assert!(w.sent().is_empty());
}

#[test]
fn guests_are_offered_from_here_from_mail_and_as_written() {
    let mut w = World::new();
    meeting(&mut w, &[CARA], json!([]));
    w.sent();

    let here = w.read("/guests?q=ben");
    assert_eq!(
        (&here[0]["kind"], &here[0]["id"]),
        (&json!("user"), &json!(BEN.0))
    );
    let written = w.read(&format!("/guests?q={DAN}"));
    assert_eq!(
        (&written[0]["kind"], &written[0]["address"]),
        (&json!("mail"), &json!(DAN))
    );
    assert!(w.read("/guests?q=dan@").as_array().unwrap().is_empty());
    assert_eq!(w.page("/")["me"]["mail"], "anna@example.org");
}

#[test]
fn an_open_page_hears_of_new_mail() {
    let mut w = World::new();
    let about = Subject::new("mailbox", ANNA.0);
    let Answer::Page(screen) = w.visit(Method::Get, "/", &json!({})) else {
        panic!("no page");
    };
    assert!(screen.watch.iter().any(|watch| watch.about == about));

    w.app
        .deliver(platform::MAIL_CHANGED, ANNA.0.to_owned())
        .unwrap();

    assert_eq!(w.app.stand_ins().changes, [about]);
}

#[test]
fn a_note_of_a_guest_is_seen_by_the_organizer_and_by_no_other_guest() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    let made = meeting(&mut w, &[CARA, DAN], json!([]));
    w.sent();
    let note = |text: &str| reply(&made, CARA, "ACCEPTED", &format!("COMMENT:{text}\r\n"));

    w.replies(CARA, &note("Ten minutes\\, late"));
    let seen = |w: &mut World| w.events(MARCH, APRIL)[0]["participants"][CARA]["note"].clone();
    assert_eq!(seen(&mut w), "Ten minutes, late");
    w.replies(CARA, &note("On time"));
    assert_eq!(seen(&mut w), "On time");

    let event = w.events(MARCH, APRIL)[0].clone();
    w.change(&event, "all", None, json!({"title": "Renamed"}));
    assert_eq!(seen(&mut w), "On time");
    let sent = w.sent();
    assert!(!sent.is_empty() && sent.iter().all(|one| !one.file.contains("On time")));
}

#[test]
fn another_time_of_a_guest_outside_stands_at_the_guest() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    let made = meeting(&mut w, &[CARA, DAN], json!([]));
    w.sent();
    let said = reply(&made, CARA, "TENTATIVE", "").replace(
        "PARTSTAT=TENTATIVE",
        "PARTSTAT=TENTATIVE;X-ACLOUD-PROPOSED=20270304T150000Z/20270304T160000Z",
    );

    w.replies(CARA, &said);

    let guest = w.events(MARCH, APRIL)[0]["participants"][CARA].clone();
    assert_eq!(
        guest["proposed"],
        json!({"start": 1_804_172_400, "end": 1_804_176_000})
    );
}

#[test]
fn a_mail_speaks_the_language_of_the_organizer() {
    let mut w = World::new();
    w.app.set_language("de");
    let made = meeting(&mut w, &[CARA], json!([]));

    let sent = w.sent().remove(0);
    assert_eq!(sent.subject, "Einladung: Planning");
    for part in [
        "Anna Berg (anna@example.org) lädt dich zu diesem Termin ein.",
        "Dienstag, 2. März 2027, 9:00 – 10:00",
        "Gäste: ",
    ] {
        assert!(sent.text.contains(part), "{}", sent.text);
    }
    w.change(&made, "all", None, json!({"title": "Plan"}));
    assert_eq!(w.sent()[0].subject, "Geändert: Plan");
}
