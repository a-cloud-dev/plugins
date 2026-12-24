use acloud::db;
use acloud::events::platform::PERSON_REMOVED;
use acloud::prelude::Result;

use crate::common::*;
use crate::dav::{PERSONAL, count, event, sync, token};

const LEFT: [&str; 4] = [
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

    fn sql(&mut self, statement: &'static str) {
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
    assert_eq!(left, [1, 1, 0, 1]);

    w.app.deliver(PERSON_REMOVED, BEN.0).unwrap();
    let left = LEFT.map(|statement| w.app.run(|| row_count(statement)).unwrap());
    assert_eq!(left, [0; 4]);
}
