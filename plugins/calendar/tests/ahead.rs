use crate::common::*;
use acloud::Timestamp;
use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::shell::AgendaEntry;

const MARCH_SECOND: i64 = 1_803_945_600;
const DAY: i64 = 86_400;
const HOUR: i64 = 3600;

impl World {
    fn day(&mut self, start: i64) -> Vec<AgendaEntry> {
        let at = Timestamp::from_unix_seconds;
        self.app.agenda(at(start), at(start + DAY)).unwrap()
    }

    fn titles(&mut self, start: i64) -> Vec<String> {
        self.day(start).into_iter().map(|one| one.title).collect()
    }

    fn adds(&mut self, title: &str, start: &str, more: &Value) -> Value {
        let own = self.own();
        let mut wanted = fields(title, start);
        for (name, value) in more.as_object().into_iter().flatten() {
            wanted[name] = value.clone();
        }
        self.create(&own, wanted, json!([]))
    }

    fn lasts_all_day(&mut self, title: &str, start: &str) {
        let more = json!({"showWithoutTime": true, "timeZone": null, "duration": "P1D"});
        self.adds(title, start, &more);
    }
}

#[test]
fn the_day_ahead_has_no_hidden_calendars() {
    let mut w = World::new();
    w.adds("Review", "2027-03-02T09:00:00", &json!({}));
    assert_eq!(w.titles(MARCH_SECOND), ["Review"]);

    let shown = format!("/calendars/{}/shown", w.own());
    w.call(Method::Put, &shown, &json!({"shown": false}));

    assert!(w.day(MARCH_SECOND).is_empty());
}

#[test]
fn the_day_ahead_has_no_cancelled_events() {
    let mut w = World::new();
    w.adds(
        "Review",
        "2027-03-02T09:00:00",
        &json!({"status": "cancelled"}),
    );
    w.adds("Lunch", "2027-03-02T12:00:00", &json!({}));

    assert_eq!(w.titles(MARCH_SECOND), ["Lunch"]);
}

#[test]
fn a_whole_day_stands_on_its_own_date_in_every_zone_and_has_no_time() {
    for hours in [0, 1, 5, -5, -11, 12] {
        let mut w = World::new();
        w.lasts_all_day("Before", "2027-03-01T00:00:00");
        w.lasts_all_day("Fair", "2027-03-02T00:00:00");
        w.lasts_all_day("After", "2027-03-03T00:00:00");

        let day = w.day(MARCH_SECOND - hours * HOUR);

        assert_eq!(day.len(), 1, "{hours}: {day:?}");
        assert_eq!(day[0].title, "Fair");
        assert!(day[0].starts_at.is_none());
    }
}

#[test]
fn what_one_has_declined_is_not_in_the_day_ahead() {
    let mut w = World::new();
    let own = w.own();
    let wanted = with_guests(&mut w, "Planning", &[BEN.0]);
    let start = wanted["start"].as_str().unwrap()[..10].to_owned();
    assert_eq!(start, "2027-03-02");
    w.create(&own, wanted, json!([]));
    w.act(BEN);
    assert_eq!(w.titles(MARCH_SECOND), ["Planning"]);

    let copy = w.events(MARCH_SECOND, MARCH_SECOND + DAY)[0].clone();
    let no = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": "declined"});
    w.call(Method::Post, "/events/answer", &no);

    assert!(w.day(MARCH_SECOND).is_empty());
    w.act(ANNA);
    assert_eq!(w.titles(MARCH_SECOND), ["Planning"]);
}

#[test]
fn a_changed_date_of_a_series_shows_its_own_title_and_none_is_empty() {
    let mut w = World::new();
    let own = w.own();
    let daily = json!([{"frequency": "daily", "interval": 1}]);
    let made = w.create(&own, fields("Round", "2027-03-01T09:00:00"), daily);
    w.change(
        &made,
        "this",
        Some("2027-03-02T09:00:00"),
        json!({"title": "Long round"}),
    );
    w.adds("", "2027-03-02T12:00:00", &json!({}));

    assert_eq!(w.titles(MARCH_SECOND), ["Long round", "(No title)"]);
    assert_eq!(w.titles(MARCH_SECOND + DAY), ["Round"]);
}
