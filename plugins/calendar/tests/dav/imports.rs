use acloud::http::Method;
use acloud::serde_json::{Value, json};

use super::{Reply, event};
use crate::common::{ANNA, BEN, World};

const DAY: &str = "20270302T090000Z";

fn feed(events: &[String]) -> String {
    let bare = |text: &String| {
        let from = text.find("BEGIN:VEVENT").unwrap();
        let to = text.find("END:VCALENDAR").unwrap();
        text[from..to].to_owned()
    };
    let all: String = events.iter().map(bare).collect();
    format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{all}END:VCALENDAR\r\n")
}

impl World {
    fn import(&mut self, calendar: &str, events: &[String]) -> Value {
        let text = feed(events);
        let path = format!("/calendars/{calendar}/import");
        self.call(Method::Post, &path, &json!({"text": text}))
    }

    fn at(&mut self, who: &str, name: &str) -> (u16, String) {
        let path = format!("/remote.php/dav/calendars/{who}/{name}");
        let reply = self.dav("GET", &path, &[], "");
        (reply.status, reply.text())
    }
}

#[test]
fn a_second_import_changes_the_event_a_phone_wrote_and_keeps_its_name() {
    let mut w = World::new();
    let own = w.own();
    let written = w.put("from-phone.ics", &event("known", DAY, ""));
    assert_eq!(written.status, 201);
    let renamed = event("known", DAY, "").replace("SUMMARY:Event known", "SUMMARY:Anew");
    let odd = event("a/b", DAY, "");
    let twin = event("a?b", DAY, "");

    let done = w.import(&own, &[renamed, odd, twin]);

    assert_eq!((&done["added"], &done["updated"]), (&json!(2), &json!(1)));
    let (status, text) = w.at(ANNA.0, "personal/from-phone.ics");
    assert!(status == 200 && text.contains("SUMMARY:Anew"), "{text}");
    assert_eq!(w.events(1_803_859_200, 1_806_537_600).len(), 3);
}

#[test]
fn an_import_into_a_shared_calendar_leaves_what_is_hidden_alone() {
    let mut w = World::new();
    let own = w.own();
    for (uid, class) in [("secret", "PRIVATE"), ("half", "CONFIDENTIAL")] {
        let data = event(uid, DAY, &format!("CLASS:{class}\r\n"));
        assert_eq!(w.put(&format!("{uid}.ics"), &data).status, 201);
    }
    w.share(&own, "edit");
    w.act(BEN);
    let taken = ["secret", "half", "new"].map(|uid| event(uid, DAY, "LOCATION:Stolen\r\n"));

    let done = w.import(&own, &taken);

    assert_eq!((&done["added"], &done["skipped"]), (&json!(1), &json!(2)));
    w.act(ANNA);
    for name in ["personal/secret.ics", "personal/half.ics"] {
        let (status, text) = w.at(ANNA.0, name);
        assert!(status == 200 && !text.contains("Stolen"), "{text}");
    }
}

#[test]
fn what_was_deleted_and_imported_again_is_there_for_a_phone() {
    let mut w = World::new();
    let own = w.own();
    let first = event("again", DAY, "");
    w.import(&own, std::slice::from_ref(&first));
    let path = "/remote.php/dav/calendars/anna/personal/again.ics";
    assert_eq!(w.dav("DELETE", path, &[], "").status, 204);

    w.import(&own, &[first]);

    assert_eq!(w.at(ANNA.0, "personal/again.ics").0, 200);
    let body = r#"<d:sync-collection xmlns:d="DAV:"><d:sync-token/><d:sync-level>1</d:sync-level><d:prop><d:getetag/></d:prop></d:sync-collection>"#;
    let home = "/remote.php/dav/calendars/anna/personal/";
    let told = w.dav("REPORT", home, &[("depth", "1")], body).text();
    assert_eq!(told.matches("again.ics").count(), 1, "{told}");
    assert!(!told.contains("404"), "{told}");
}
