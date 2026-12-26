use super::{HOME, PERSONAL, Reply, count, event, sync, token};
use crate::common::World;

const TEAM: &str = "/remote.php/dav/calendars/anna/team/";
const MAKE: &str = r#"<B:mkcalendar xmlns:B="urn:ietf:params:xml:ns:caldav"><A:set xmlns:A="DAV:"><A:prop><A:displayname>Team</A:displayname><D:calendar-color xmlns:D="http://apple.com/ns/ical/" symbolic-color="blue">#1BADF8FF</D:calendar-color><B:calendar-free-busy-set><YES/></B:calendar-free-busy-set></A:prop></A:set></B:mkcalendar>"#;
const HOMEWARD: &str = r#"<A:propfind xmlns:A="DAV:"><A:prop><A:current-user-privilege-set/><A:displayname/><A:owner/><A:resourcetype/><A:sync-token/><B:supported-calendar-component-set xmlns:B="urn:ietf:params:xml:ns:caldav"/><C:getctag xmlns:C="http://calendarserver.org/ns/"/></A:prop></A:propfind>"#;

fn multiget(names: &[&str]) -> String {
    let hrefs: String = names
        .iter()
        .map(|name| format!("<A:href>{TEAM}{name}</A:href>"))
        .collect();
    format!(
        r#"<B:calendar-multiget xmlns:B="urn:ietf:params:xml:ns:caldav"><A:prop xmlns:A="DAV:"><A:getetag/><B:calendar-data/></A:prop>{hrefs}</B:calendar-multiget>"#
    )
    .replace("<A:href>", "<A:href xmlns:A=\"DAV:\">")
}

fn with_two_events() -> (World, String) {
    let mut world = World::new();
    assert_eq!(world.dav("MKCALENDAR", TEAM, &[], MAKE).status, 201);
    let start = token(&world.report(TEAM, &sync("")));
    for (name, day) in [("a", "20260310T090000Z"), ("b", "20260510T090000Z")] {
        let path = format!("{TEAM}{name}.ics");
        let written = world.dav(
            "PUT",
            &path,
            &[("if-none-match", "*")],
            &event(name, day, ""),
        );
        assert_eq!(written.status, 201, "{}", written.text());
    }
    (world, start)
}

#[test]
fn a_phone_finds_its_calendars_and_makes_one() {
    let mut world = World::new();
    assert_eq!(world.dav("OPTIONS", HOME, &[], "").status, 200);
    let home = world.propfind(HOME, "1", HOMEWARD);
    assert!(home.contains(PERSONAL), "{home}");
    assert_eq!(world.dav("MKCALENDAR", TEAM, &[], MAKE).status, 201);
    let made = world.propfind(TEAM, "0", HOMEWARD);
    assert!(made.contains("<d:displayname>Team</d:displayname>"));
    assert_eq!(count(&world.report(TEAM, &sync("")), "<d:response>"), 0);
}

#[test]
fn a_phone_lists_asks_for_a_range_and_syncs() {
    let (mut world, start) = with_two_events();
    let listed = world.propfind(TEAM, "1", "");
    assert_eq!(count(&listed, "<d:response>"), 3);
    let march = world.report(TEAM, super::MARCH);
    assert!(
        march.contains("a.ics") && !march.contains("b.ics"),
        "{march}"
    );
    let changes = world.report(TEAM, &sync(&start));
    assert_eq!(count(&changes, "<d:response>"), 2);
    let data = world.report(TEAM, &multiget(&["a.ics", "b.ics"]));
    assert_eq!(count(&data, "<cal:calendar-data>"), 2);
    let gone = world.dav("DELETE", &format!("{TEAM}a.ics"), &[], "");
    assert_eq!(gone.status, 204);
    let later = world.report(TEAM, &sync(&token(&changes)));
    assert_eq!(count(&later, "404 Not Found"), 1, "{later}");
    assert_eq!(count(&later, "<d:response>"), 1);
    assert_eq!(world.dav("DELETE", TEAM, &[], "").status, 204);
    assert_eq!(
        world.dav("PROPFIND", TEAM, &[("depth", "0")], "").status,
        404
    );
}
