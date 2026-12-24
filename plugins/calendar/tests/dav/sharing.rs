use acloud::http::Method;
use acloud::serde_json::{Value, json};

use super::{PERSONAL, Reply, event, sync, token};
use crate::common::{ANNA, BEN, MIA, World};

const BENS: &str = "/remote.php/dav/calendars/ben/";
const SHARED: &str = "/remote.php/dav/calendars/ben/personal_shared_by_anna/";
const MIAS: &str = "/remote.php/dav/calendars/mia/personal_shared_by_anna/";
const PROPS: &str = r#"<d:propfind xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns"><d:prop><d:displayname/><oc:owner-principal/><oc:read-only/><d:current-user-privilege-set/></d:prop></d:propfind>"#;
const QUERY: &str = r#"<c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT"/></c:comp-filter></c:filter></c:calendar-query>"#;

fn secrets() -> (World, String) {
    let mut w = World::new();
    let own = w.own();
    let details = "LOCATION:Room 5\r\nDESCRIPTION:Do not tell\r\n";
    for (name, day, class) in [
        ("open", "20260310T090000Z", ""),
        ("hidden", "20260311T090000Z", "CLASS:PRIVATE\r\n"),
        ("secret", "20260312T090000Z", "CLASS:CONFIDENTIAL\r\n"),
    ] {
        let data = event(name, day, &format!("{details}{class}"));
        assert_eq!(w.put(&format!("{name}.ics"), &data).status, 201);
    }
    (w, own)
}

impl World {
    fn status(&mut self, who: (&str, &str), method: &str, path: &str) -> u16 {
        self.act(who);
        self.dav(method, path, &[], "").status
    }

    fn new_event(&mut self, who: (&str, &str), folder: &str, uid: &str) -> u16 {
        self.act(who);
        let data = event(uid, "20260401T090000Z", "");
        self.dav("PUT", &format!("{folder}{uid}.ics"), &[], &data)
            .status
    }

    fn grant(&mut self, kind: &str, id: &str, calendar: &str, role: &str) -> Value {
        let wanted = json!({"id": id, "kind": kind, "role": role});
        self.call(
            Method::Put,
            &format!("/calendars/{calendar}/shares"),
            &wanted,
        )
    }

    fn may_grant(&mut self, id: &str, calendar: &str, role: &str) -> bool {
        let wanted = json!({"id": id, "kind": "user", "role": role});
        !self.refused(
            Method::Put,
            &format!("/calendars/{calendar}/shares"),
            &wanted,
        )
    }
}

#[test]
fn a_reader_finds_the_shared_calendar_and_only_what_is_shown() {
    let (mut w, own) = secrets();
    assert_eq!(w.status(BEN, "GET", &format!("{SHARED}open.ics")), 404);
    w.act(ANNA);
    w.share(&own, "view");
    w.act(BEN);

    let home = w.propfind(BENS, "1", PROPS);
    assert!(home.contains(SHARED), "{home}");
    assert!(home.contains("(Anna Berg)</d:displayname>"), "{home}");
    assert!(home.contains("<oc:read-only>1</oc:read-only>"), "{home}");
    assert!(home.contains(
        "<oc:owner-principal>/remote.php/dav/principals/users/anna/</oc:owner-principal>"
    ));
    let listed = w.propfind(SHARED, "1", "");
    assert!(listed.contains("open.ics") && listed.contains("secret.ics"));
    assert!(!listed.contains("hidden.ics"), "{listed}");
    let changes = w.report(SHARED, &sync(""));
    assert!(!changes.contains("hidden.ics"), "{changes}");
    let found = w.report(SHARED, QUERY);
    assert!(found.contains("Event open") && found.contains("SUMMARY:Busy"));
    assert!(!found.contains("Event hidden") && !found.contains("Event secret"));

    assert_eq!(w.status(BEN, "GET", &format!("{SHARED}hidden.ics")), 404);
    let masked = w.dav("GET", &format!("{SHARED}secret.ics"), &[], "").text();
    assert!(masked.contains("SUMMARY:Busy") && masked.contains("20260312T090000Z"));
    for word in ["Event secret", "Room 5", "Do not tell", "LOCATION"] {
        assert!(!masked.contains(word), "{masked}");
    }
}

#[test]
fn a_reader_writes_nothing_and_an_editor_writes_into_the_owners_calendar() {
    let (mut w, own) = secrets();
    w.share(&own, "view");
    assert_eq!(w.new_event(BEN, SHARED, "new"), 403);
    assert_eq!(w.status(BEN, "DELETE", &format!("{SHARED}open.ics")), 403);
    let nobody = format!("{BENS}personal_shared_by_mia/");
    assert_eq!(w.status(BEN, "GET", &format!("{nobody}open.ics")), 404);

    w.act(ANNA);
    let before = token(&w.report(PERSONAL, &sync("")));
    w.share(&own, "edit");
    assert_eq!(w.new_event(BEN, SHARED, "new"), 201);
    assert_eq!(w.status(ANNA, "GET", &format!("{PERSONAL}new.ics")), 200);
    let changes = w.report(PERSONAL, &sync(&before));
    assert!(changes.contains("new.ics"), "{changes}");

    let over = |uid| event(uid, "20260401T090000Z", "");
    w.act(BEN);
    for (name, status) in [("hidden", 404), ("secret", 403)] {
        let path = format!("{SHARED}{name}.ics");
        assert_eq!(w.dav("PUT", &path, &[], &over(name)).status, status);
        assert_eq!(w.dav("DELETE", &path, &[], "").status, status);
    }
    w.act(ANNA);
    let kept = w.dav("GET", &format!("{PERSONAL}hidden.ics"), &[], "");
    assert!(kept.text().contains("Room 5"));
}

#[test]
fn whoever_leaves_a_calendar_takes_nothing_with_them() {
    let (mut w, own) = secrets();
    w.share(&own, "edit");

    assert_eq!(w.status(BEN, "DELETE", SHARED), 204);

    assert_eq!(w.status(BEN, "GET", &format!("{SHARED}open.ics")), 404);
    assert_eq!(w.status(ANNA, "GET", &format!("{PERSONAL}open.ics")), 200);
}

#[test]
fn a_calendar_shared_as_busy_only_does_not_exist_for_phones() {
    let (mut w, own) = secrets();
    w.share(&own, "busy");
    w.act(BEN);

    assert!(!w.propfind(BENS, "1", "").contains("shared_by"));
    let headers = [("depth", "0")];
    assert_eq!(w.dav("PROPFIND", SHARED, &headers, "").status, 404);
    assert_eq!(w.status(BEN, "GET", &format!("{SHARED}open.ics")), 404);
}

#[test]
fn a_group_opens_a_calendar_and_the_better_right_counts() {
    let (mut w, own) = secrets();
    w.app.stand_ins().add_group("team", "Team", &[BEN.0, MIA.0]);
    w.share(&own, "view");
    assert_eq!(w.new_event(MIA, MIAS, "early"), 404);
    w.act(ANNA);
    let shares = w.grant("group", "team", &own, "edit");
    assert_eq!(w.new_event(BEN, SHARED, "one"), 201);
    assert_eq!(w.new_event(MIA, MIAS, "two"), 201);
    assert_eq!(w.status(MIA, "DELETE", MIAS), 403);

    let all = shares.as_array().unwrap();
    let team = all.iter().find(|one| one["kind"] == "group").unwrap();
    let id = team["id"].as_str().unwrap();
    w.act(ANNA);
    let address = format!("/calendars/{own}/shares/{id}");
    w.call(Method::Delete, &address, &json!({}));

    assert_eq!(w.new_event(BEN, SHARED, "three"), 403);
    assert_eq!(w.new_event(MIA, MIAS, "four"), 404);
}

#[test]
fn only_the_owner_gives_the_right_to_manage() {
    let (mut w, own) = secrets();
    w.share_with(MIA.0, &own, "edit");
    w.act(MIA);
    assert!(!w.may_grant(BEN.0, &own, "view"));
    let address = format!("/calendars/{own}/shares");
    assert!(w.refused(Method::Get, &address, &json!({})));

    w.act(ANNA);
    assert!(!w.may_grant(ANNA.0, &own, "view"));
    w.share_with(MIA.0, &own, "manage");
    w.act(MIA);
    assert!(!w.may_grant(BEN.0, &own, "manage"));
    assert!(w.may_grant(BEN.0, &own, "view"));
    assert!(!w.may_grant(BEN.0, &own, "manage"));
    assert!(w.may_grant(BEN.0, &own, "edit"));
}
