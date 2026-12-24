use std::thread;
use std::time::{Duration, Instant};

use super::{MARCH, PERSONAL, Reply, count, event, sync, token};
use crate::common::World;

#[test]
fn calendar_queries_find_events_in_a_range_including_recurrences() {
    let mut world = World::new();
    for (name, start, extra) in [
        ("inside", "20260310T090000Z", ""),
        ("outside", "20200310T090000Z", ""),
        ("weekly", "20260105T090000Z", "RRULE:FREQ=WEEKLY\r\n"),
        ("ended", "20260105T090000Z", "RRULE:FREQ=WEEKLY;COUNT=3\r\n"),
    ] {
        world.put(&format!("{name}.ics"), &event(name, start, extra));
    }
    let xml = world.report(PERSONAL, MARCH);
    assert!(
        xml.contains("inside.ics") && xml.contains("weekly.ics"),
        "{xml}"
    );
    assert!(!xml.contains("outside.ics") && !xml.contains("ended.ics"));
    assert!(xml.contains("<cal:calendar-data>BEGIN:VCALENDAR&#13;"));
    let todo = MARCH.replace("VEVENT", "VTODO");
    assert_eq!(count(&world.report(PERSONAL, &todo), "<d:response>"), 0);
}

#[test]
fn multiget_returns_what_exists_and_404_for_the_rest() {
    let mut world = World::new();
    world.put("a.ics", &event("a", "20260310T090000Z", ""));
    let body = format!(
        r#"<c:calendar-multiget xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:d="DAV:"><d:prop><d:getetag/><c:calendar-data/></d:prop><d:href>{PERSONAL}a.ics</d:href><d:href>{PERSONAL}missing.ics</d:href><d:href>/remote.php/dav/calendars/ben/personal/a.ics</d:href></c:calendar-multiget>"#
    );
    let xml = world.report(PERSONAL, &body);
    assert_eq!(count(&xml, "<d:response>"), 3);
    assert!(xml.contains("<cal:calendar-data>") && xml.contains("UID:a"));
    assert_eq!(count(&xml, "404 Not Found"), 2);
}

#[test]
fn sync_collection_reports_changes_and_deletions_since_a_token() {
    let mut world = World::new();
    world.put("a.ics", &event("a", "20260310T090000Z", ""));
    world.put("b.ics", &event("b", "20260311T090000Z", ""));
    let first = world.report(PERSONAL, &sync(""));
    assert_eq!(count(&first, "<d:response>"), 2);
    assert_eq!(token(&first), "http://sabre.io/ns/sync/2");
    world.dav("DELETE", &format!("{PERSONAL}a.ics"), &[], "");
    world.put("b.ics", &event("b", "20260312T090000Z", ""));
    world.put("c.ics", &event("c", "20260313T090000Z", ""));
    let delta = world.report(PERSONAL, &sync(&token(&first)));
    assert_eq!(count(&delta, "<d:response>"), 3, "{delta}");
    assert!(delta.contains("a.ics</d:href><d:status>HTTP/1.1 404 Not Found"));
    assert!(delta.contains("b.ics") && delta.contains("c.ics"));
    assert_eq!(token(&delta), "http://sabre.io/ns/sync/5");
    for bad in ["http://other/9", "http://sabre.io/ns/sync/99"] {
        let refused = world.dav("REPORT", PERSONAL, &[], &sync(bad));
        assert_eq!(refused.status, 403);
        assert!(refused.text().contains("valid-sync-token"));
    }
}

#[test]
fn a_name_deleted_and_written_again_is_told_once_as_changed() {
    let mut world = World::new();
    world.put("a.ics", &event("a", "20260310T090000Z", ""));
    let before = token(&world.report(PERSONAL, &sync("")));
    world.dav("DELETE", &format!("{PERSONAL}a.ics"), &[], "");
    let written = world.put("a.ics", &event("other", "20260311T090000Z", ""));
    assert_eq!(written.status, 201);
    let delta = world.report(PERSONAL, &sync(&before));
    assert_eq!(count(&delta, "<d:response>"), 1, "{delta}");
    assert!(delta.contains(&written.header("etag")) && !delta.contains("404"));
}

#[test]
fn two_writers_and_a_reader_in_between_lose_no_change() {
    const EACH: usize = 40;
    let mut world = World::new();
    world.propfind(PERSONAL, "0", "");
    let writers: Vec<_> = ["x", "y"]
        .map(|who| {
            let session = world.app.session();
            thread::spawn(move || {
                let mut other = World {
                    read_mails: 0,
                    app: session.open().expect("a second session"),
                };
                for at in 0..EACH {
                    let uid = format!("{who}{at}");
                    let data = event(&uid, "20260310T090000Z", "");
                    assert_eq!(other.put(&format!("{uid}.ics"), &data).status, 201);
                }
            })
        })
        .into_iter()
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    let mut since = String::new();
    let mut rounds = 0;
    loop {
        let is_last = writers.iter().all(|writer| writer.is_finished());
        let delta = world.report(PERSONAL, &sync(&since));
        since = token(&delta);
        let names = delta.split("personal/").skip(1);
        seen.extend(names.filter_map(|rest| Some(rest.split_once(".ics")?.0.to_owned())));
        rounds += 1;
        if is_last {
            break;
        }
        thread::sleep(Duration::from_millis(1));
    }
    for writer in writers {
        writer.join().expect("writer");
    }
    assert_eq!(seen.len(), 2 * EACH, "after {rounds} rounds");
    assert!(rounds > 2);
    assert!(since.ends_with(&format!("/{}", 2 * EACH)));
}

#[test]
fn a_hostile_recurrence_rule_costs_little() {
    let mut world = World::new();
    let started = Instant::now();
    let endless = "RRULE:FREQ=SECONDLY;COUNT=999999999\r\n";
    let hostile = event("boom", "20260310T090000Z", endless);
    assert_eq!(world.put("boom.ics", &hostile).status, 201);
    for at in 0..20 {
        let data = event(
            &format!("e{at}"),
            "20260310T090000Z",
            "RRULE:FREQ=SECONDLY\r\n",
        );
        world.put(&format!("e{at}.ics"), &data);
    }
    let found = world.report(PERSONAL, MARCH);
    assert_eq!(count(&found, "<d:response>"), 21);
    assert!(
        started.elapsed() < Duration::from_secs(20),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn hostile_xml_is_refused() {
    let mut world = World::new();
    let bomb = r#"<!DOCTYPE x [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;">]><d:propfind xmlns:d="DAV:"><d:prop>&b;</d:prop></d:propfind>"#;
    let deep = format!("{}{}", "<a>".repeat(200), "</a>".repeat(200));
    let unknown = r#"<d:propfind xmlns:d="DAV:">&b;</d:propfind>"#;
    for body in [bomb, &deep, unknown, "<open"] {
        let refused = world.dav("PROPFIND", PERSONAL, &[("depth", "0")], body);
        assert_eq!(refused.status, 400, "{body}");
    }
    let endless = world.dav("PROPFIND", PERSONAL, &[("depth", "infinity")], "");
    assert_eq!(endless.status, 403);
    assert!(endless.text().contains("propfind-finite-depth"));
    assert_eq!(world.dav("REPORT", PERSONAL, &[], "").status, 400);
    assert_eq!(world.dav("REPORT", PERSONAL, &[], "<x/>").status, 501);
    assert_eq!(world.dav("LOCK", PERSONAL, &[], "").status, 405);
}
