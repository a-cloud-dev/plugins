use super::{HOME, PERSONAL, Reply, count, event};
use crate::common::World;

const MAKE: &str = r#"<c:mkcalendar xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:d="DAV:" xmlns:i="http://apple.com/ns/ical/"><d:set><d:prop><d:displayname>Team</d:displayname><i:calendar-color>#336699</i:calendar-color><c:supported-calendar-component-set><c:comp name="VEVENT"/></c:supported-calendar-component-set></d:prop></d:set></c:mkcalendar>"#;
const LOOK: &str = r#"<d:propfind xmlns:d="DAV:" xmlns:i="http://apple.com/ns/ical/"><d:prop><d:displayname/><i:calendar-color/></d:prop></d:propfind>"#;
const CHANGE: &str = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:set><d:prop><d:displayname>Crew</d:displayname><c:calendar-description>All hands</c:calendar-description></d:prop></d:set></d:propertyupdate>"#;

#[test]
fn a_client_finds_the_first_calendar() {
    let mut world = World::new();
    let ask = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:cs="http://calendarserver.org/ns/"><d:prop><d:resourcetype/><d:displayname/><cs:getctag/><d:sync-token/><c:supported-calendar-component-set/><d:supported-report-set/><d:current-user-privilege-set/><d:owner/></d:prop></d:propfind>"#;
    let home = world.propfind(HOME, "1", ask);
    assert!(
        home.contains(&format!("<d:href>{PERSONAL}</d:href>")),
        "{home}"
    );
    assert!(home.contains("<d:resourcetype><d:collection/><cal:calendar/></d:resourcetype>"));
    assert!(home.contains("<d:displayname>Personal</d:displayname>"));
    assert!(home.contains("<cs:getctag>http://sabre.io/ns/sync/0</cs:getctag>"));
    assert!(home.contains("<cal:comp name=\"VEVENT\"/>") && home.contains("cal:calendar-query"));
    assert!(home.contains("/remote.php/dav/principals/users/anna/"));
}

#[test]
fn calendars_can_be_created_changed_and_removed() {
    let mut world = World::new();
    let team = format!("{HOME}team/");
    let made = world.dav("MKCALENDAR", &team, &[], MAKE);
    assert_eq!(made.status, 201, "{}", made.text());
    assert_eq!(world.dav("MKCALENDAR", &team, &[], MAKE).status, 405);
    let listed = world.propfind(&team, "0", LOOK);
    assert!(listed.contains("<d:displayname>Team</d:displayname>") && listed.contains("#336699"));
    let changed = world.dav("PROPPATCH", &team, &[], CHANGE).text();
    assert!(changed.contains("200 OK"), "{changed}");
    let after = world.propfind(&team, "0", LOOK);
    assert!(after.contains("<d:displayname>Crew</d:displayname>"));
    let description = "<c:calendar-description>All hands</c:calendar-description>";
    let bad = CHANGE.replace(description, "<d:getetag>x</d:getetag>");
    let refused = world.dav("PROPPATCH", &team, &[], &bad).text();
    assert!(refused.contains("403 Forbidden") && refused.contains("424"));
    assert_eq!(world.dav("DELETE", &team, &[], "").status, 204);
    assert_eq!(world.dav("DELETE", PERSONAL, &[], "").status, 403);
    let plain = format!("{HOME}plain/");
    assert_eq!(world.dav("MKCOL", &plain, &[], "").status, 403);
    let below = format!("{HOME}a/b/");
    assert_eq!(world.dav("MKCALENDAR", &below, &[], "").status, 405);
}

#[test]
fn the_ctag_moves_with_every_change() {
    let mut world = World::new();
    let ask = r#"<d:propfind xmlns:d="DAV:" xmlns:cs="http://calendarserver.org/ns/"><d:prop><cs:getctag/></d:prop></d:propfind>"#;
    let mut seen = vec![world.propfind(PERSONAL, "0", ask)];
    for name in ["a", "b"] {
        world.put(&format!("{name}.ics"), &event(name, "20260310T090000Z", ""));
        seen.push(world.propfind(PERSONAL, "0", ask));
    }
    world.dav("DELETE", &format!("{PERSONAL}a.ics"), &[], "");
    seen.push(world.propfind(PERSONAL, "0", ask));
    assert!(seen.windows(2).all(|pair| pair[0] != pair[1]));
    assert!(seen[3].contains("sync/3"));
}

#[test]
fn a_person_has_at_most_a_hundred_calendars() {
    let mut world = World::new();
    for at in 1..100 {
        let path = format!("{HOME}c{at}/");
        assert_eq!(world.dav("MKCALENDAR", &path, &[], "").status, 201);
    }
    let one_more = world.dav("MKCALENDAR", &format!("{HOME}more/"), &[], "");
    assert_eq!(one_more.status, 507);
    let home = world.propfind(HOME, "1", "");
    assert_eq!(count(&home, "<cal:calendar/>"), 100);
}
