use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const DAYS: [&str; 5] = [
    "2027-03-02",
    "2027-03-03",
    "2027-03-04",
    "2027-03-05",
    "2027-03-06",
];

fn at(day: &str) -> String {
    format!("{day}T09:00:00")
}

fn word_of(event: &Value, day: &str, person: &str) -> String {
    let single = &event["recurrenceOverrides"][at(day).as_str()]["participants"];
    let people = if single.is_null() {
        &event["participants"]
    } else {
        single
    };
    let said = &people[person]["participationStatus"];
    said.as_str().unwrap_or("nobody").to_owned()
}

fn words(event: &Value, person: &str) -> [String; 5] {
    DAYS.map(|day| word_of(event, day, person))
}

impl World {
    fn five_days(&mut self, guests: &[&str]) -> Value {
        let own = self.own();
        let wanted = with_guests(self, "Planning", guests);
        self.create(&own, wanted, json!([{"frequency": "daily", "count": 5}]))
    }

    fn series_of(&mut self, who: (&str, &str)) -> Value {
        self.act(who);
        self.events(MARCH, APRIL)[0].clone()
    }

    fn says(&mut self, status: &str, day: Option<&str>, is_following: bool) -> Answer {
        let copy = self.series_of(BEN);
        let said = json!({
            "calendarId": copy["calendarId"], "uid": copy["uid"], "status": status,
            "recurrenceId": day.map(at), "following": is_following,
        });
        self.visit(Method::Post, "/events/answer", &said)
    }

    fn notices(&mut self) -> usize {
        std::mem::take(&mut self.app.stand_ins().notifications).len()
    }
}

#[test]
fn an_answer_from_one_date_on_leaves_the_earlier_ones_as_they_were() {
    let mut w = World::new();
    w.five_days(&[BEN.0]);
    w.says("accepted", None, false);
    w.says("tentative", Some(DAYS[1]), false);
    w.says("tentative", Some(DAYS[4]), false);
    w.notices();

    let answer = w.says("declined", Some(DAYS[2]), true);
    assert!(matches!(answer, Answer::Data(_)));
    assert_eq!(w.notices(), 1);
    for who in [ANNA, BEN] {
        let held = w.series_of(who);
        let said = words(&held, BEN.0);
        let wanted = ["accepted", "tentative", "declined", "declined", "declined"];
        assert_eq!(said, wanted, "{}", who.0);
        assert_eq!(held["recurrenceRules"][0]["count"], 5);
    }
}

#[test]
fn dates_before_that_were_never_answered_stay_open_for_both() {
    let mut w = World::new();
    w.five_days(&[BEN.0]);
    w.says("accepted", Some(DAYS[3]), true);
    for who in [ANNA, BEN] {
        let said = words(&w.series_of(who), BEN.0);
        let open = "needs-action";
        assert_eq!(said, [open, open, open, "accepted", "accepted"]);
    }
    w.says("declined", Some(DAYS[0]), true);
    assert_eq!(words(&w.series_of(ANNA), BEN.0), ["declined"; 5]);
    let wrong = w.says("declined", Some("2027-03-20"), true);
    assert!(!matches!(wrong, Answer::Data(_)));
}

#[test]
fn an_organizer_outside_is_answered_for_one_date_or_for_all() {
    let mut w = World::new();
    w.app.stand_ins().confirm_address(BEN.0, "ben@example.org");
    let text = [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//probe//EN",
        "BEGIN:VEVENT",
        "UID:theirs",
        "DTSTAMP:20270301T080000Z",
        "DTSTART:20270302T090000",
        "DTEND:20270302T100000",
        "RRULE:FREQ=DAILY;COUNT=5",
        "SUMMARY:Theirs",
        "ORGANIZER:mailto:eve@outside.example",
        "ATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:ben@example.org",
        "END:VEVENT",
        "END:VCALENDAR",
        "",
    ];
    w.act(BEN);
    let place = "/remote.php/dav/calendars/ben/personal/theirs.ics";
    let kind = [("content-type", "text/calendar")];
    assert_eq!(w.dav("PUT", place, &kind, &text.join("\r\n")).status, 201);
    let refused = w.says("accepted", Some(DAYS[2]), true);
    assert!(!matches!(refused, Answer::Data(_)));
    assert!(w.sent().is_empty());
    assert_eq!(w.series_of(BEN)["recurrenceOverrides"], json!({}));
    let one = w.says("accepted", Some(DAYS[2]), false);
    assert!(matches!(one, Answer::Data(_)));
}

#[test]
fn guests_of_a_whole_series_come_and_go_on_dates_somebody_answered_alone() {
    let mut w = World::new();
    w.five_days(&[BEN.0]);
    w.says("declined", Some(DAYS[1]), false);

    let now = w.series_of(ANNA);
    let mut guests = now["participants"].clone();
    guests[MIA.0] = with_guests(&mut w, "", &[MIA.0])["participants"][MIA.0].clone();
    guests[BEN.0]["roles"] = json!(["optional"]);
    w.change(&now, "all", None, json!({"participants": guests}));
    let mine = w.series_of(ANNA);
    assert_eq!(word_of(&mine, DAYS[1], BEN.0), "declined");
    assert_eq!(word_of(&mine, DAYS[1], MIA.0), "needs-action");
    let single = &mine["recurrenceOverrides"][at(DAYS[1]).as_str()]["participants"];
    assert_eq!(single[BEN.0]["roles"], json!(["optional"]));

    guests = mine["participants"].clone();
    guests.as_object_mut().unwrap().remove(BEN.0);
    w.change(&mine, "all", None, json!({"participants": guests}));
    let mine = w.series_of(ANNA);
    assert_eq!(words(&mine, BEN.0), ["nobody"; 5]);
    assert_eq!(words(&mine, MIA.0), ["needs-action"; 5]);
}
