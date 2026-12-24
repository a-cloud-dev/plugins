use super::{HOME, PERSONAL, Reply, count, event, sync, token};
use crate::common::{BEN, World};

#[test]
fn objects_are_stored_and_served_as_they_were_sent() {
    let mut world = World::new();
    let path = format!("{PERSONAL}one.ics");
    let data = event("one", "20260310T090000Z", "");
    let created = world.put("one.ics", &data);
    assert_eq!(created.status, 201, "{}", created.text());
    let etag = created.header("etag");
    assert!(etag.starts_with('"'));
    let served = world.dav("GET", &path, &[], "");
    assert_eq!(served.text(), data);
    let kind = "text/calendar; charset=utf-8; component=vevent";
    assert_eq!(served.header("content-type"), kind);
    assert_eq!(served.header("etag"), etag);
    let head = world.dav("HEAD", &path, &[], "");
    assert!(head.body.is_empty() && head.header("etag") == etag);
}

#[test]
fn objects_are_listed_and_guarded_by_etags() {
    let mut world = World::new();
    let path = format!("{PERSONAL}one.ics");
    let data = event("one", "20260310T090000Z", "");
    let etag = world.put("one.ics", &data).header("etag");
    for guard in [("if-match", "\"stale\""), ("if-none-match", "*")] {
        assert_eq!(world.dav("PUT", &path, &[guard], &data).status, 412);
    }
    let newer = event("one", "20260311T090000Z", "");
    let updated = world.dav("PUT", &path, &[("if-match", &etag)], &newer);
    assert_eq!(updated.status, 204);
    let fresh = updated.header("etag");
    assert_ne!(fresh, etag);
    let listing = world.propfind(PERSONAL, "1", "");
    assert_eq!(count(&listing, "<d:response>"), 2);
    assert!(listing.contains(&format!("<d:href>{path}</d:href>")));
    assert!(listing.contains(&format!("<d:getetag>{fresh}</d:getetag>")));
    assert_eq!(
        world
            .dav("DELETE", &path, &[("if-match", "\"stale\"")], "")
            .status,
        412
    );
    assert_eq!(
        world
            .dav("DELETE", &path, &[("if-match", &fresh)], "")
            .status,
        204
    );
    assert_eq!(world.dav("GET", &path, &[], "").status, 404);
}

#[test]
fn a_refused_write_leaves_the_sync_token_alone() {
    let mut world = World::new();
    world.put("one.ics", &event("one", "20260310T090000Z", ""));
    let before = token(&world.report(PERSONAL, &sync("")));
    let path = format!("{PERSONAL}one.ics");
    let data = event("one", "20260311T090000Z", "");
    assert_eq!(
        world
            .dav("PUT", &path, &[("if-none-match", "*")], &data)
            .status,
        412
    );
    assert_eq!(world.put("two.ics", &data).status, 409);
    assert_eq!(token(&world.report(PERSONAL, &sync(""))), before);
}

#[test]
fn bad_objects_and_clashing_uids_are_refused() {
    let mut world = World::new();
    let data = event("same", "20260310T090000Z", "");
    assert_eq!(world.put("a.ics", &data).status, 201);
    let clash = world.put("b.ics", &data);
    assert_eq!(clash.status, 409);
    assert!(clash.text().contains("no-uid-conflict"));
    assert_eq!(world.put("c.ics", "not a calendar").status, 400);
    let fill = "X-FILL:aaaaaaaaaaaaaaaaaaaa\r\n".repeat(60_000);
    let huge = event("huge", "20260310T090000Z", &fill);
    assert_eq!(world.put("huge.ics", &huge).status, 413);
    let nowhere = format!("{HOME}nowhere/x.ics");
    assert_eq!(world.dav("PUT", &nowhere, &[], &data).status, 404);
}

#[test]
fn the_largest_event_comes_back_as_it_was_sent() {
    let mut world = World::new();
    let line = "X-FILL:äöü€aaaaaaaaaaaaaaaaaa\r\n";
    let fill = line.repeat(1_040_000 / line.len());
    let data = event("large", "20260310T090000Z", &fill);
    assert_eq!(world.put("large.ics", &data).status, 201);
    let served = world.dav("GET", &format!("{PERSONAL}large.ics"), &[], "");
    assert_eq!(served.status, 200);
    assert!(served.text() == data);
    let small = event("large", "20260310T090000Z", "");
    assert_eq!(world.put("large.ics", &small).status, 204);
    let served = world.dav("GET", &format!("{PERSONAL}large.ics"), &[], "");
    assert!(served.text() == small);
}

#[test]
fn nobody_reaches_the_calendar_of_someone_else() {
    let mut world = World::new();
    let data = event("secret", "20260310T090000Z", "");
    world.put("s.ics", &data);
    world.act(BEN);
    for path in [
        format!("{PERSONAL}s.ics"),
        PERSONAL.to_owned(),
        HOME.to_owned(),
    ] {
        assert_eq!(world.dav("GET", &path, &[], "").status, 404, "{path}");
        let found = world.dav("PROPFIND", &path, &[("depth", "0")], "");
        assert_eq!(found.status, 404, "{path}");
    }
    let write = world.dav("PUT", &format!("{PERSONAL}x.ics"), &[], &data);
    assert_eq!(write.status, 404);
    let own = "/remote.php/dav/calendars/ben/personal/s.ics";
    assert_eq!(world.dav("GET", own, &[], "").status, 404);
    assert_eq!(world.dav("PUT", own, &[], &data).status, 201);
}

#[test]
fn objects_are_copied_and_moved_between_own_calendars() {
    let mut world = World::new();
    let team = format!("{HOME}team/");
    world.dav("MKCALENDAR", &team, &[], "");
    world.put("a.ics", &event("a", "20260310T090000Z", ""));
    let here = token(&world.report(PERSONAL, &sync("")));
    let there = token(&world.report(&team, &sync("")));
    let from = format!("{PERSONAL}a.ics");
    let to = format!("{team}a.ics");
    let copied = world.dav("COPY", &from, &[("destination", &to)], "");
    assert_eq!(copied.status, 201, "{}", copied.text());
    let refused = [("destination", to.as_str()), ("overwrite", "F")];
    assert_eq!(world.dav("MOVE", &from, &refused, "").status, 412);
    let moved = world.dav("MOVE", &from, &[("destination", &to)], "");
    assert_eq!(moved.status, 204, "{}", moved.text());
    let left = world.report(PERSONAL, &sync(&here));
    assert_eq!(count(&left, "404 Not Found"), 1, "{left}");
    let reached = world.report(&team, &sync(&there));
    assert_eq!(count(&reached, "<d:response>"), 1);
    assert!(reached.contains(&moved.header("etag")));
    let ben = "/remote.php/dav/calendars/ben/personal/a.ics";
    assert_eq!(
        world.dav("MOVE", &to, &[("destination", ben)], "").status,
        403
    );
    assert_eq!(world.dav("MOVE", &to, &[], "").status, 400);
    let renamed = format!("{team}b.ics");
    assert_eq!(
        world
            .dav("MOVE", &to, &[("destination", &renamed)], "")
            .status,
        201
    );
    assert_eq!(world.dav("GET", &to, &[], "").status, 404);
}
