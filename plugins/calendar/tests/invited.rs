use crate::common::*;
use acloud::Result;
use acloud::http::Method;
use acloud::serde_json::{Value, json};
use calendar::api::dates::{self, Invited, Reply};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const EIGHT: i64 = 1_803_974_400;
const CARA: &str = "cara@outside.example";
const DAN: &str = "dan@outside.example";
const START: &str = "20270302T090000";

struct Ask<'a> {
    method: &'a str,
    sequence: u32,
    start: &'a str,
    more: &'a str,
}

const FIRST: Ask<'_> = Ask {
    method: "REQUEST",
    sequence: 0,
    start: START,
    more: "",
};

fn file(ask: &Ask<'_>) -> String {
    let Ask {
        method,
        sequence,
        start,
        more,
    } = ask;
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Other//EN\r\nMETHOD:{method}\r\nBEGIN:VEVENT\r\nUID:theirs-1\r\nSEQUENCE:{sequence}\r\nDTSTAMP:20270101T00000{sequence}Z\r\nDTSTART;TZID=Europe/Berlin:{start}\r\nDURATION:PT1H\r\nSUMMARY:Garden plan\r\nLOCATION:Shed\r\n{more}ORGANIZER;CN=Cara Land;SCHEDULE-STATUS=1.2:mailto:{CARA}\r\nATTENDEE;PARTSTAT=NEEDS-ACTION;RSVP=TRUE:mailto:anna@example.org\r\nATTENDEE;CN=Dan;PARTSTAT=ACCEPTED:mailto:{DAN}\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:x\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

impl World {
    fn invitation(&mut self, text: &str) -> Option<Invited> {
        self.app.run(|| dates::invitation(text.to_owned())).unwrap()
    }

    fn respond(&mut self, text: &str, answer: Reply) -> Result<()> {
        self.app.run(|| dates::respond(text.to_owned(), answer))
    }

    fn arrives(&mut self, from: &str, text: &str) {
        let subject = "Garden plan";
        let mail = |w: &mut Self| w.app.stand_ins().mail.receive(ANNA.0, from, subject, "");
        let id = mail(self);
        let name = ("invite.ics", "text/calendar");
        self.app
            .stand_ins()
            .add_mail_attachment(ANNA.0, &id, name.0, name.1, text.as_bytes());
        self.call(Method::Post, "/answers", &json!({}));
    }

    fn mine(&mut self) -> Value {
        let all = self.events(MARCH, APRIL);
        assert_eq!(all.len(), 1);
        all[0].clone()
    }
}

fn my_answer(event: &Value) -> Value {
    event["participants"][ANNA.0]["participationStatus"].clone()
}

#[test]
fn an_invitation_is_shown_and_enters_nothing() {
    let mut w = World::new();

    let shown = w.invitation(&file(&FIRST)).unwrap();

    assert_eq!(
        (shown.title.as_str(), shown.place.as_str()),
        ("Garden plan", "Shed")
    );
    assert_eq!((shown.start, shown.end), (EIGHT, EIGHT + 3600));
    assert_eq!(
        (shown.organizer.as_str(), shown.address.as_str()),
        ("Cara Land", CARA)
    );
    assert!(shown.is_guest && shown.answer.is_none());
    assert!(!shown.called_off && !shown.outdated && !shown.repeats && !shown.whole_day);
    assert!(w.events(MARCH, APRIL).is_empty());
}

#[test]
fn an_answer_enters_the_event_and_tells_only_the_organizer() {
    let mut w = World::new();
    let text = file(&FIRST);
    w.respond(&text, Reply::Yes).unwrap();

    let event = w.mine();
    assert_eq!(event["title"], "Garden plan");
    assert_eq!(my_answer(&event), "accepted");
    assert_eq!(event["alerts"], json!([{"minutesBefore": 30}]));
    let sent = w.sent();
    assert_eq!(
        (sent.len(), sent[0].to.as_slice()),
        (1, [CARA.to_owned()].as_slice())
    );
    assert_eq!(sent[0].subject, "Accepted: Garden plan");
    let file = &sent[0].file;
    assert!(file.contains("METHOD:REPLY\r\n"), "{file}");
    assert!(
        file.contains("PARTSTAT=ACCEPTED:mailto:anna@example.org"),
        "{file}"
    );
    assert!(!file.contains(DAN) && !file.contains("X-ACLOUD"), "{file}");

    assert!(matches!(
        w.invitation(&text).unwrap().answer,
        Some(Reply::Yes)
    ));
    w.respond(&text, Reply::No).unwrap();
    assert_eq!(my_answer(&w.mine()), "declined");
    assert!(w.sent()[0].file.contains("PARTSTAT=DECLINED"));
}

#[test]
fn what_is_no_invitation_is_told_apart() {
    let mut w = World::new();
    let good = file(&FIRST);
    let two = good.replace(
        "END:VEVENT\r\n",
        "END:VEVENT\r\nBEGIN:VEVENT\r\nUID:b\r\nDTSTART:20270302T090000Z\r\nEND:VEVENT\r\n",
    );
    let large = good.replace("Shed", &"x".repeat(200_000));
    for bad in [
        String::new(),
        "BEGIN:VCALENDAR".to_owned(),
        good.replace("METHOD:REQUEST\r\n", ""),
        good.replace("REQUEST", "PUBLISH"),
        good.replace(CARA, "not an address"),
        good.replace(&format!("mailto:{CARA}"), "principal:principals/users/ben"),
        good.replace(&format!("DTSTART;TZID=Europe/Berlin:{START}\r\n"), ""),
        two,
        large,
    ] {
        assert!(w.invitation(&bad).is_none(), "{:.200}", bad);
        assert!(w.respond(&bad, Reply::Yes).is_err());
    }
    let others = good.replace("anna@example.org", "eve@example.org");
    assert!(!w.invitation(&others).unwrap().is_guest);
    assert!(w.respond(&others, Reply::Yes).is_err());
    let off = file(&Ask {
        method: "CANCEL",
        ..FIRST
    });
    assert!(w.invitation(&off).unwrap().called_off);
    assert!(w.respond(&off, Reply::Yes).is_err());
    assert!(w.events(MARCH, APRIL).is_empty());
    assert!(w.sent().is_empty());
}

#[test]
fn a_stranger_cannot_change_an_event_by_its_uid() {
    let mut w = World::new();
    let own = w.own();
    let made = w.create(&own, fields("Mine", "2027-03-02T09:00:00"), json!([]));
    let text = file(&FIRST).replace("theirs-1", made["uid"].as_str().unwrap());

    assert!(w.invitation(&text).unwrap().answer.is_none());
    assert!(w.respond(&text, Reply::Yes).is_err());
    assert_eq!(w.mine()["title"], "Mine");
    assert!(w.sent().is_empty());
}

#[test]
fn what_the_organizer_changes_reaches_an_event_one_has_answered() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    let text = file(&FIRST);
    w.arrives(CARA, &text);
    assert!(w.events(MARCH, APRIL).is_empty());
    w.respond(&text, Reply::Yes).unwrap();
    let event = w.mine();
    w.change(
        &event,
        "all",
        None,
        json!({"alerts": [{"minutesBefore": 5}], "color": "#112233"}),
    );
    w.sent();

    let renamed =
        |sequence, title: &str| file(&Ask { sequence, ..FIRST }).replace("Garden plan", title);
    w.arrives(DAN, &renamed(1, "Forged"));
    assert_eq!(w.mine()["title"], "Garden plan");
    w.arrives(CARA, &renamed(1, "Garden party"));
    let event = w.mine();
    assert_eq!(
        (&event["title"], my_answer(&event)),
        (&json!("Garden party"), json!("accepted"))
    );
    assert_eq!(
        (&event["alerts"], &event["color"]),
        (&json!([{"minutesBefore": 5}]), &json!("#112233"))
    );
    assert!(w.invitation(&text).unwrap().outdated);
    assert!(w.respond(&text, Reply::No).is_err());

    w.arrives(
        CARA,
        &file(&Ask {
            sequence: 2,
            start: "20270302T140000",
            ..FIRST
        }),
    );
    let event = w.mine();
    assert_eq!(
        (&event["start"], my_answer(&event)),
        (&json!("2027-03-02T14:00:00"), json!("needs-action"))
    );

    w.arrives(
        CARA,
        &file(&Ask {
            method: "CANCEL",
            sequence: 3,
            start: "20270302T140000",
            more: "",
        }),
    );
    assert_eq!(w.mine()["status"], "cancelled");
    assert!(w.sent().is_empty());
}

#[test]
fn one_date_of_a_series_is_called_off_and_the_rest_stays() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    w.respond(
        &file(&Ask {
            more: "RRULE:FREQ=DAILY;COUNT=4\r\n",
            ..FIRST
        }),
        Reply::Yes,
    )
    .unwrap();

    let day = "RECURRENCE-ID;TZID=Europe/Berlin:20270303T090000\r\n";
    let one = |method, sequence, start| {
        file(&Ask {
            method,
            sequence,
            start,
            more: day,
        })
    };
    w.arrives(CARA, &one("REQUEST", 1, "20270303T110000"));
    let series = w.mine();
    assert_eq!(series["recurrenceRules"][0]["count"], 4);
    assert_eq!(
        series["recurrenceOverrides"]["2027-03-03T09:00:00"]["start"],
        "2027-03-03T11:00:00"
    );

    w.arrives(CARA, &one("CANCEL", 2, "20270303T110000"));
    let series = w.mine();
    assert_eq!(series["status"], "confirmed");
    assert_eq!(
        series["recurrenceOverrides"]["2027-03-03T09:00:00"]["excluded"],
        true
    );
}

#[test]
fn whoever_deletes_an_invitation_declines_it() {
    let mut w = World::new();
    let others = format!("ATTENDEE;CN=Dan;PARTSTAT=ACCEPTED:mailto:{DAN}\r\n");
    let alone = file(&FIRST).replace(&others, "");
    assert!(!alone.contains(DAN));
    w.respond(&alone, Reply::Yes).unwrap();
    w.sent();
    let event = w.mine();
    let input = json!({"calendarId": event["calendarId"], "uid": event["uid"], "scope": "all", "recurrenceId": null, "expectedSequence": event["sequence"]});

    let gone = w.call(Method::Post, "/events/delete", &input);

    assert_eq!(gone["notNotified"], json!([]));
    let sent = w.sent();
    assert_eq!(sent[0].to, [CARA]);
    assert!(sent[0].file.contains("PARTSTAT=DECLINED"));
}

#[test]
fn a_forged_mail_in_ones_own_name_changes_nothing() {
    let mut w = World::new();
    w.call(Method::Post, "/answers", &json!({}));
    let own = w.own();
    let held = file(&FIRST).replace(CARA, "anna@example.org");
    let import = format!("/calendars/{own}/import");
    w.call(Method::Post, &import, &json!({"text": held}));
    let forged = file(&Ask {
        method: "CANCEL",
        sequence: 9,
        ..FIRST
    });

    w.arrives(
        "anna@example.org",
        &forged.replace(CARA, "anna@example.org"),
    );

    assert_eq!(w.mine()["status"], "confirmed");
}

#[test]
fn a_note_goes_with_the_answer_and_stays_with_ones_own_event() {
    let mut w = World::new();
    w.respond(&file(&FIRST), Reply::Yes).unwrap();
    w.sent();
    let event = w.mine();
    let say = |w: &mut World, status: &str, note: &str| {
        let input = json!({"calendarId": event["calendarId"], "uid": event["uid"], "status": status, "note": note});
        w.call(Method::Post, "/events/answer", &input);
        w.sent().remove(0)
    };

    let sent = say(&mut w, "tentative", "Ten minutes; \"late\",\nsorry");

    assert_eq!(sent.to, [CARA]);
    assert!(
        sent.text.starts_with(
            "Anna Berg (anna@example.org) may be coming.\n\nTen minutes; 'late', sorry\n"
        ),
        "{}",
        sent.text
    );
    assert!(
        sent.file
            .contains("COMMENT:Ten minutes\\; 'late'\\, sorry\r\n"),
        "{}",
        sent.file
    );
    assert!(!sent.file.contains("X-RESPONSE"), "{}", sent.file);
    let note = w.mine()["participants"][ANNA.0]["note"].clone();
    assert_eq!(note, "Ten minutes; 'late', sorry");

    let input =
        json!({"calendarId": event["calendarId"], "uid": event["uid"], "status": "declined"});
    w.call(Method::Post, "/events/answer", &input);
    assert_eq!(w.mine()["participants"][ANNA.0].get("note"), None);
}

#[test]
fn another_time_goes_out_by_mail_in_words_and_comes_back_in_the_event() {
    let mut w = World::new();
    w.respond(&file(&FIRST), Reply::Yes).unwrap();
    w.sent();
    let event = w.mine();
    let input = json!({"calendarId": event["calendarId"], "uid": event["uid"], "status": "tentative", "note": "", "proposed": {"start": 1_804_172_400, "end": 1_804_176_000}});

    w.call(Method::Post, "/events/answer", &input);

    let sent = w.sent().remove(0);
    assert!(
        sent.text
            .contains("Another time is proposed: Thursday, March 4, 2027, "),
        "{}",
        sent.text
    );
    let flat = sent.file.replace("\r\n ", "");
    assert!(
        flat.contains("X-ACLOUD-PROPOSED=20270304T150000Z/20270304T160000Z"),
        "{flat}"
    );
}
