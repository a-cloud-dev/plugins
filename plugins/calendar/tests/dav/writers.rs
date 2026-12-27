use std::thread;
use std::time::Duration;

use acloud::db::statement;

use super::{PERSONAL, Reply, event};
use crate::common::World;

/// Sends both writes of one event while a third holds its calendar, so that
/// each is on its way before either is made.
fn at_once(world: &mut World, etag: &str, method: &'static str) -> Vec<u16> {
    let writers = ["phone", "laptop"].map(|who| {
        let (session, etag) = (world.app.session(), etag.to_owned());
        move || {
            let mut other = World {
                read_mails: 0,
                app: session.open().expect("a second session"),
            };
            let path = format!("{PERSONAL}one.ics");
            let data = event("one", "20260311T090000Z", &format!("LOCATION:{who}\r\n"));
            other
                .dav(method, &path, &[("if-match", &etag)], &data)
                .status
        }
    });
    let started = world.app.run(|| {
        statement(r#"UPDATE "calendar" SET "seq" = "seq""#).execute()?;
        let started = writers.map(thread::spawn);
        thread::sleep(Duration::from_millis(1500));
        Ok(started)
    });
    let started = started.expect("held").into_iter();
    let mut statuses: Vec<u16> = started
        .map(|writer| writer.join().expect("a writer"))
        .collect();
    statuses.sort_unstable();
    statuses
}

fn stored(world: &mut World) -> String {
    let data = event("one", "20260310T090000Z", "");
    world.put("one.ics", &data).header("etag")
}

#[test]
fn of_two_programs_writing_one_event_exactly_one_is_told_it_changed() {
    for method in ["PUT", "DELETE"] {
        let mut world = World::new();
        let etag = stored(&mut world);

        assert_eq!(at_once(&mut world, &etag, method), [204, 412], "{method}");
    }
}

#[test]
fn a_list_of_etags_matches_one_of_them_or_changes_nothing() {
    let mut world = World::new();
    let etag = stored(&mut world);
    let path = format!("{PERSONAL}one.ics");
    let data = event("one", "20260311T090000Z", "");
    for method in ["PUT", "DELETE"] {
        for header in [r#""wrong", "other""#, "", r#""open"#] {
            let answer = world.dav(method, &path, &[("if-match", header)], &data);
            assert_eq!(answer.status, 412, "{method} {header:?}");
        }
    }
    let missing = format!("{PERSONAL}two.ics");
    let any = world.dav("PUT", &missing, &[("if-match", "*")], &data);
    assert_eq!(any.status, 412);
    let listed = format!(r#""wrong", {etag}"#);
    let kept = world.dav("PUT", &path, &[("if-match", &listed)], &data);
    assert_eq!(kept.status, 204);
}
