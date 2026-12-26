use acloud::db;
use acloud::events::platform::PERSON_REMOVED;
use acloud::http::Method;
use acloud::prelude::Result;
use acloud::serde_json::{Value, json};

use crate::common::*;
use crate::dav::{PERSONAL, count, event, sync, token};

const EARLY: i64 = 1_772_323_200;
const LATE: i64 = 1_775_001_600;
const LEFT: [&str; 5] = [
    r#"SELECT count(*) FROM "trash""#,
    r#"SELECT count(*) FROM "calendar""#,
    r#"SELECT count(*) FROM "event""#,
    r#"SELECT count(*) FROM "gone""#,
    r#"SELECT count(*) FROM "message""#,
];

fn row_count(statement: &'static str) -> Result<i64> {
    let found = db::statement(statement).one::<(i64,)>()?;
    Ok(found.map_or(0, |(count,)| count))
}

impl World {
    fn written(&mut self, names: &[&str]) {
        for name in names {
            let data = event(name, "20260310T090000Z", "");
            assert_eq!(self.put(&format!("{name}.ics"), &data).status, 201);
        }
    }

    pub fn sql(&mut self, statement: &'static str) {
        self.app.run(|| db::statement(statement).execute()).unwrap();
    }

    fn since(&mut self, token: &str) -> (u16, String) {
        let reply = self.dav("REPORT", PERSONAL, &[("depth", "1")], &sync(token));
        (reply.status, String::from_utf8(reply.body).unwrap())
    }

    fn deleted(&mut self, name: &str) -> String {
        let path = format!("{PERSONAL}{name}.ics");
        assert_eq!(self.dav("DELETE", &path, &[], "").status, 204);
        token(&self.since("").1)
    }
}

#[test]
fn old_deletions_are_forgotten_and_older_tokens_refused() {
    let mut w = World::new();
    w.written(&["a", "b", "c"]);
    let old = token(&w.since("").1);
    let floor = w.deleted("a");
    w.sql(r#"UPDATE "gone" SET "at" = 0"#);
    w.deleted("b");

    w.app.run_job("tidy", "").unwrap();
    w.app.run_job("tidy", "").unwrap();

    let (status, refused) = w.since(&old);
    assert_eq!(status, 403);
    assert!(refused.contains("valid-sync-token"), "{refused}");
    let (status, later) = w.since(&floor);
    assert_eq!((status, count(&later, "404 Not Found")), (207, 1));
    let (status, whole) = w.since("");
    assert_eq!((status, count(&whole, "<d:response>")), (207, 1));
}

#[test]
fn only_the_latest_changes_are_remembered() {
    let mut w = World::new();
    w.written(&["a", "b"]);
    let old = token(&w.since("").1);
    let floor = w.deleted("a");
    w.sql(r#"UPDATE "calendar" SET "seq" = "seq" + 9999"#);
    w.app.run_job("tidy", "").unwrap();
    assert_eq!(w.since(&old).0, 207);
    w.sql(r#"UPDATE "calendar" SET "seq" = "seq" + 1"#);

    w.app.run_job("tidy", "").unwrap();

    assert_eq!(w.since(&old).0, 403);
    assert_eq!(w.since(&floor).0, 207);
}

#[test]
fn nothing_stays_of_a_person_who_was_removed() {
    let mut w = World::new();
    let name = "principal:principals/users/";
    let guests = format!("ORGANIZER:{name}anna\r\nATTENDEE:{name}anna\r\nATTENDEE:{name}ben\r\n");
    w.put("plan.ics", &event("plan", "20260310T090000Z", &guests));
    w.written(&["a"]);
    w.deleted("a");
    w.act(BEN);
    w.own();

    w.app.deliver(PERSON_REMOVED, ANNA.0).unwrap();
    let left = LEFT.map(|statement| w.app.run(|| row_count(statement)).unwrap());
    assert_eq!(left, [0, 1, 1, 0, 1]);

    w.app.deliver(PERSON_REMOVED, BEN.0).unwrap();
    let left = LEFT.map(|statement| w.app.run(|| row_count(statement)).unwrap());
    assert_eq!(left, [0; 5]);
}

fn thrown(w: &mut World) -> Vec<Value> {
    w.read("/trash")["thrown"].as_array().unwrap().clone()
}

fn restored(w: &mut World, one: &Value) -> Value {
    let address = format!("/trash/{}/restore", one["id"]);
    w.call(Method::Post, &address, &json!({}))
}

#[test]
fn a_deleted_event_waits_in_the_trash_and_comes_back_once() {
    let mut w = World::new();
    w.written(&["a", "b"]);
    w.deleted("a");
    let waiting = thrown(&mut w);
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0]["event"]["title"], "Event a");
    assert_eq!(w.events(EARLY, LATE).len(), 1);

    let back = restored(&mut w, &waiting[0]);
    assert_eq!(back["changes"][0]["after"]["title"], "Event a");
    assert_eq!(w.events(EARLY, LATE).len(), 2);
    assert!(thrown(&mut w).is_empty());
    let address = format!("/trash/{}/restore", waiting[0]["id"]);
    assert!(w.refused(Method::Post, &address, &json!({})));

    w.undo(&back);
    assert_eq!(thrown(&mut w).len(), 1);
    w.written(&["a"]);
    assert!(thrown(&mut w).is_empty());
}

#[test]
fn the_trash_is_emptied_by_hand_and_after_thirty_days() {
    let mut w = World::new();
    w.written(&["a", "b", "c"]);
    for name in ["a", "b", "c"] {
        w.deleted(name);
    }
    let waiting = thrown(&mut w);
    let one = format!("/trash/{}", waiting[0]["id"]);
    w.visit(Method::Delete, &one, &json!({}));
    assert_eq!(thrown(&mut w).len(), 2);

    w.sql(r#"UPDATE "trash" SET "at" = 0 WHERE "uid" = 'a'"#);
    assert_eq!(thrown(&mut w).len(), 1);
    w.app.run_job("tidy", "").unwrap();
    let left = w.app.run(|| row_count(r#"SELECT count(*) FROM "trash""#));
    assert_eq!(left.unwrap(), 1);
    w.visit(Method::Delete, "/trash", &json!({}));
    assert!(thrown(&mut w).is_empty());
}

#[test]
fn only_who_may_write_sees_the_trash_and_no_private_events_of_others() {
    let mut w = World::new();
    let own = w.own();
    for (title, privacy) in [("Lunch", "public"), ("Doctor", "private")] {
        let mut told = fields(title, "2026-03-02T09:00:00");
        told["privacy"] = json!(privacy);
        let made = w.create(&own, told, json!([]));
        let gone = json!({"calendarId": own, "uid": made["uid"], "scope": "all", "recurrenceId": null, "expectedSequence": made["sequence"]});
        w.call(Method::Post, "/events/delete", &gone);
    }
    let all = thrown(&mut w);
    assert_eq!(all.len(), 2);

    w.share(&own, "view");
    w.act(BEN);
    assert!(thrown(&mut w).is_empty());
    w.act(ANNA);
    w.share(&own, "edit");
    w.act(BEN);
    let seen = thrown(&mut w);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0]["event"]["title"], "Lunch");
    let private = format!("/trash/{}/restore", all[0]["id"]);
    assert!(w.refused(Method::Post, &private, &json!({})));
    w.visit(Method::Delete, "/trash", &json!({}));
    w.act(ANNA);
    let left = thrown(&mut w);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["event"]["title"], "Doctor");
}
