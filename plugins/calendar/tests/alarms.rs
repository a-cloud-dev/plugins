use acloud::serde_json::json;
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
    fn alarmed(&mut self, uid: &str, starts_in: i64, extra: &str) {
        let data = with_alarm(uid, starts_in, extra);
        let reply = self.put(&format!("{uid}.ics"), &data);
        assert!(matches!(reply.status, 201 | 204));
    }

    fn last_looked(&mut self, ago: i64) {
        let at = Timestamp::now().unix_seconds() - ago;
        let back = || {
            db::statement(r#"UPDATE "event" SET "rings" = $1 WHERE "rings" < 9000000000"#)
                .bind(at)
                .execute()
        };
        self.app.run(back).unwrap();
    }

    fn rung(&mut self) -> Vec<(String, String)> {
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

#[test]
fn a_guest_is_reminded_by_the_own_alarm() {
    let mut w = World::new();
    let name = "principal:principals/users/";
    let guests = format!("ORGANIZER:{name}anna\r\nATTENDEE:{name}anna\r\nATTENDEE:{name}ben\r\n");
    let start = stamp(Timestamp::now().unix_seconds() + 4 * MINUTE);
    w.put("plan.ics", &event("plan", &start, &guests));
    w.act(BEN);
    let path = "/remote.php/dav/calendars/ben/personal/plan.ics";
    let copy = String::from_utf8(w.dav("GET", path, &[], "").body).unwrap();
    let with_alarm = copy.replace("END:VEVENT", &format!("{ALARM}END:VEVENT"));
    assert_eq!(w.dav("PUT", path, &[], &with_alarm).status, 204);
    w.last_looked(2 * MINUTE);

    let told = w.rung();

    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].0, BEN.0);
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
