use acloud::http::Method;
use acloud::serde_json::{Value, json};
use acloud::{Timestamp, db};

use crate::common::*;
use crate::dav::event;

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const ALARM: &str = "BEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\n";

fn with_alarm(uid: &str, starts_in: i64, extra: &str) -> String {
    let start = stamp(Timestamp::now().unix_seconds() + starts_in);
    event(uid, &start, &format!("{extra}{ALARM}"))
}

impl World {
    pub(crate) fn alarmed(&mut self, uid: &str, starts_in: i64, extra: &str) {
        let data = with_alarm(uid, starts_in, extra);
        let reply = self.put(&format!("{uid}.ics"), &data);
        assert!(matches!(reply.status, 201 | 204));
    }

    pub fn last_looked(&mut self, ago: i64) {
        let at = Timestamp::now().unix_seconds() - ago;
        let back = || {
            db::statement(r#"UPDATE "event" SET "rings" = $1 WHERE "rings" < 9000000000"#)
                .bind(at)
                .execute()
        };
        self.app.run(back).unwrap();
    }

    pub fn rung(&mut self) -> Vec<(String, String)> {
        self.app.stand_ins().notifications.clear();
        self.app.run_job("ring", "").unwrap();
        let told = std::mem::take(&mut self.app.stand_ins().notifications);
        told.into_iter()
            .map(|(people, what)| (people.join(","), format!("{what:?}")))
            .collect()
    }
}

#[test]
fn an_alarm_rings_once_and_only_for_the_owner() {
    let mut w = World::new();
    let own = w.own();
    w.share(&own, "edit");
    w.alarmed("secret", 4 * MINUTE, "CLASS:PRIVATE\r\n");
    w.last_looked(2 * MINUTE);

    let first = w.rung();

    assert_eq!(first.len(), 1);
    assert_eq!(first[0].0, ANNA.0);
    assert!(first[0].1.contains("Event secret"), "{}", first[0].1);
    assert!(w.rung().is_empty());
}

#[test]
fn an_alarm_missed_for_more_than_an_hour_stays_silent() {
    let mut w = World::new();
    w.alarmed("missed", 5 * MINUTE - HOUR - MINUTE, "");
    w.alarmed("late", 5 * MINUTE - HOUR + MINUTE, "");
    w.last_looked(2 * HOUR);

    let told = w.rung();

    assert_eq!(told.len(), 1);
    assert!(told[0].1.contains("Event late"));
}

#[test]
fn a_series_rings_for_every_date_that_is_left() {
    let mut w = World::new();
    let weekly = "RRULE:FREQ=WEEKLY\r\n";
    w.alarmed("weekly", 4 * MINUTE - 7 * DAY, weekly);
    let today = stamp(Timestamp::now().unix_seconds() + 4 * MINUTE);
    let without = format!("{weekly}EXDATE:{today}\r\n");
    w.alarmed("left-out", 4 * MINUTE - 7 * DAY, &without);
    w.last_looked(2 * MINUTE);

    let told = w.rung();

    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].1.contains("Event weekly"));
    assert!(w.rung().is_empty());
}

#[test]
fn what_was_moved_cancelled_or_deleted_stays_silent() {
    let mut w = World::new();
    for uid in ["moved", "cancelled", "deleted"] {
        w.alarmed(uid, 4 * MINUTE, "");
    }
    w.alarmed("moved", DAY, "");
    w.alarmed("cancelled", 4 * MINUTE, "STATUS:CANCELLED\r\n");
    let path = format!("{}deleted.ics", crate::dav::PERSONAL);
    assert_eq!(w.dav("DELETE", &path, &[], "").status, 204);
    w.last_looked(2 * MINUTE);

    assert_eq!(w.rung(), []);
}

impl World {
    fn invites_ben_soon(&mut self, start: &str, more: &Value) {
        let own = self.own();
        let mut wanted = with_guests(self, "Plan", &[BEN.0]);
        wanted["start"] = json!(start);
        wanted["timeZone"] = json!("UTC");
        for (key, value) in more.as_object().into_iter().flatten() {
            wanted[key] = value.clone();
        }
        self.create(&own, wanted, json!([]));
    }

    fn choose_reminders(&mut self, timed: &Value, all_day: &Value) {
        let own = self.own();
        let mut settings = self.page("/")["settings"].clone();
        settings["reminders"] = json!({own.as_str(): {"timed": timed, "allDay": all_day}});
        self.call(Method::Put, "/settings", &settings);
    }

    fn alerts_of_the_copy(&mut self) -> Value {
        let now = Timestamp::now().unix_seconds();
        let found = self.events(now - DAY, now + 40 * DAY);
        found[0]["alerts"].clone()
    }
}

#[test]
fn a_guest_is_reminded_as_set_in_the_own_calendar() {
    let mut w = World::new();
    let soon = Timestamp::now().unix_seconds() + 4 * MINUTE;
    w.act(BEN);
    w.choose_reminders(&json!([5]), &json!([-540]));
    w.act(ANNA);
    w.invites_ben_soon(&local(soon), &json!({"alerts": []}));
    w.last_looked(2 * MINUTE);
    let told = w.rung();
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].0, BEN.0);
    w.act(BEN);
    assert_eq!(w.alerts_of_the_copy(), json!([{"minutesBefore": 5}]));
}

#[test]
fn an_invitation_for_a_whole_day_takes_the_reminders_for_whole_days() {
    let whole = json!({"showWithoutTime": true, "duration": "P1D"});
    let start = local(Timestamp::now().unix_seconds() + 2 * DAY);
    let midnight = format!("{}T00:00:00", &start[..10]);
    for (all_day, expected) in [
        (None, json!([])),
        (Some(json!([-540])), json!([{"minutesBefore": -540}])),
    ] {
        let mut w = World::new();
        w.act(BEN);
        if let Some(own) = &all_day {
            w.choose_reminders(&json!([10]), own);
        }
        w.act(ANNA);
        w.invites_ben_soon(&midnight, &whole);
        w.act(BEN);
        assert_eq!(w.alerts_of_the_copy(), expected);
    }
}

#[test]
fn whoever_declined_is_not_reminded() {
    let mut w = World::new();
    let soon = Timestamp::now().unix_seconds() + 4 * MINUTE;
    w.act(BEN);
    w.choose_reminders(&json!([5]), &json!([]));
    w.act(ANNA);
    w.invites_ben_soon(&local(soon), &json!({"alerts": []}));
    w.act(BEN);
    let now = Timestamp::now().unix_seconds();
    let copy = w.events(now - DAY, now + DAY)[0].clone();
    let no = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": "declined"});
    w.call(Method::Post, "/events/answer", &no);
    w.last_looked(2 * MINUTE);

    assert_eq!(w.rung(), []);
}

#[test]
fn an_event_written_on_the_page_rings_at_the_chosen_time() {
    let mut w = World::new();
    let own = w.own();
    let soon = Timestamp::now().unix_seconds() + 4 * MINUTE;
    let mut review = fields("Review", &local(soon));
    review["timeZone"] = json!("UTC");
    review["alerts"] = json!([{"minutesBefore": 5}]);
    w.create(&own, review, json!([]));
    w.last_looked(2 * MINUTE);

    let told = w.rung();

    assert_eq!(told.len(), 1);
    assert!(told[0].1.contains("/?event="), "{told:?}");
}

#[test]
fn one_declined_date_of_a_series_is_silent_and_the_others_ring() {
    for (is_today, expected) in [(true, 0), (false, 1)] {
        let mut w = World::new();
        let now = Timestamp::now().unix_seconds();
        let first = now + 4 * MINUTE - DAY;
        w.act(BEN);
        w.choose_reminders(&json!([5]), &json!([]));
        w.act(ANNA);
        let own = w.own();
        let mut wanted = with_guests(&mut w, "Plan", &[BEN.0]);
        wanted["start"] = json!(local(first));
        wanted["timeZone"] = json!("UTC");
        w.create(&own, wanted, daily(9));
        w.act(BEN);
        let copy = w.events(now - 2 * DAY, now + 9 * DAY)[0].clone();
        let date = local(first + if is_today { DAY } else { 2 * DAY });
        let no = json!({"calendarId": copy["calendarId"], "uid": copy["uid"], "status": "declined", "recurrenceId": date});
        w.call(Method::Post, "/events/answer", &no);
        w.last_looked(2 * MINUTE);

        assert_eq!(w.rung().len(), expected, "declined today: {is_today}");
    }
}

#[test]
fn whoever_is_invited_to_one_date_is_reminded_of_it() {
    let mut w = World::new();
    let place = stamp(Timestamp::now().unix_seconds());
    w.alarmed("alone", 4 * MINUTE, &format!("RECURRENCE-ID:{place}\r\n"));
    w.last_looked(2 * MINUTE);

    assert_eq!(w.rung().len(), 1);
}
