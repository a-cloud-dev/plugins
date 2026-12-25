use crate::common::*;
use acloud::http::Method;
use acloud::serde_json::{Value, json};

const MARCH: i64 = 1_803_859_200;
const APRIL: i64 = 1_806_537_600;
const WORD: &str = "Outside my hours";

impl World {
    fn declines_outside(&mut self, who: (&str, &str), zone: &str) {
        self.act(who);
        let mut settings = self.page("/")["settings"].clone();
        settings["declining"] = json!({"zone": zone, "note": WORD});
        self.call(Method::Put, "/settings", &settings);
        self.act(ANNA);
    }

    fn invited_at(&mut self, start: &str, rules: Value) -> Value {
        let own = self.own();
        let mut wanted = with_guests(self, "Talk", &[BEN.0, MIA.0]);
        wanted["start"] = json!(start);
        self.create(&own, wanted, rules)
    }

    fn who_heard(&mut self) -> Vec<String> {
        let told = std::mem::take(&mut self.app.stand_ins().notifications);
        told.into_iter().flat_map(|(people, _)| people).collect()
    }
}

fn answer(event: &Value, who: &str) -> Value {
    event["participants"][who]["participationStatus"].clone()
}

#[test]
fn an_invitation_outside_of_the_hours_is_declined_with_a_word() {
    let mut w = World::new();
    w.declines_outside(BEN, "Europe/Berlin");
    let made = w.invited_at("2027-03-02T19:00:00", json!([]));
    assert_eq!(answer(&made, "ben"), "declined");
    assert_eq!(made["participants"]["ben"]["note"], WORD);
    assert_eq!(answer(&made, "mia"), "needs-action");
    assert_eq!(w.who_heard(), ["mia"]);

    w.act(BEN);
    let copy = w.events(MARCH, APRIL)[0].clone();
    assert_eq!(answer(&copy, "ben"), "declined");
    let yes = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": "accepted"});
    w.call(Method::Post, "/events/answer", &yes);
    w.act(ANNA);
    let mine = w.events(MARCH, APRIL)[0].clone();
    assert_eq!(answer(&mine, "ben"), "accepted");
    let renamed = w.change(&mine, "all", None, json!({"title": "Late talk"}));
    assert_eq!(answer(&renamed["changes"][0]["after"], "ben"), "accepted");
}

#[test]
fn a_meeting_within_or_touching_the_hours_is_asked_as_ever() {
    let mut w = World::new();
    w.declines_outside(BEN, "Europe/Berlin");
    for start in [
        "2027-03-02T09:00:00",
        "2027-03-02T16:30:00",
        "2027-03-02T08:30:00",
    ] {
        let made = w.invited_at(start, json!([]));
        assert_eq!(answer(&made, "ben"), "needs-action", "{start}");
    }
    let saturday = w.invited_at("2027-03-06T10:00:00", json!([]));
    assert_eq!(answer(&saturday, "ben"), "declined");
    let touching = w.invited_at("2027-03-02T08:00:00", json!([]));
    assert_eq!(answer(&touching, "ben"), "declined");
    let past = w.invited_at("2020-03-07T10:00:00", json!([]));
    assert_eq!(answer(&past, "ben"), "needs-action");
}

#[test]
fn the_hours_count_in_the_zone_of_the_guest() {
    let mut w = World::new();
    w.declines_outside(BEN, "America/New_York");
    let morning = w.invited_at("2027-03-02T09:00:00", json!([]));
    assert_eq!(answer(&morning, "ben"), "declined");
    let evening = w.invited_at("2027-03-02T19:00:00", json!([]));
    assert_eq!(answer(&evening, "ben"), "needs-action");
}

#[test]
fn a_series_is_declined_only_when_no_date_fits() {
    let mut w = World::new();
    w.declines_outside(BEN, "Europe/Berlin");
    let mixed = w.invited_at("2027-03-06T10:00:00", daily(4));
    assert_eq!(answer(&mixed, "ben"), "needs-action");
    let late = w.invited_at("2027-03-02T20:00:00", daily(4));
    assert_eq!(answer(&late, "ben"), "declined");
}

#[test]
fn a_meeting_moved_out_of_the_hours_is_declined_and_the_guest_hears_of_it() {
    let mut w = World::new();
    w.declines_outside(BEN, "Europe/Berlin");
    let made = w.invited_at("2027-03-02T10:00:00", json!([]));
    w.who_heard();
    let moved = w.change(&made, "all", None, json!({"start": "2027-03-02T21:00:00"}));
    assert_eq!(answer(&moved["changes"][0]["after"], "ben"), "declined");
    assert_eq!(w.who_heard(), ["ben", "mia"]);
}

#[test]
fn whole_days_and_people_without_hours_are_asked_as_ever() {
    let mut w = World::new();
    w.declines_outside(BEN, "Europe/Berlin");
    let own = w.own();
    let mut day = with_guests(&mut w, "Fair", &[BEN.0]);
    day["start"] = json!("2027-03-06T00:00:00");
    day["showWithoutTime"] = json!(true);
    day["duration"] = json!("P1D");
    let day = w.create(&own, day, json!([]));
    assert_eq!(answer(&day, "ben"), "needs-action");

    w.act(BEN);
    let mut settings = w.page("/")["settings"].clone();
    settings["work"] = json!([]);
    w.call(Method::Put, "/settings", &settings);
    settings["declining"]["zone"] = json!("Mars/Base");
    assert!(w.refused(Method::Put, "/settings", &settings));
    w.act(ANNA);
    let made = w.invited_at("2027-03-02T21:00:00", json!([]));
    assert_eq!(answer(&made, "ben"), "needs-action");
}

#[test]
fn an_open_invitation_from_before_is_left_alone_until_it_moves() {
    let mut w = World::new();
    let made = w.invited_at("2027-03-02T21:00:00", json!([]));
    w.declines_outside(BEN, "Europe/Berlin");
    let renamed = w.change(&made, "all", None, json!({"title": "Late talk"}));
    assert_eq!(
        answer(&renamed["changes"][0]["after"], "ben"),
        "needs-action"
    );
}
