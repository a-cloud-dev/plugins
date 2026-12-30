use crate::common::*;
use crate::dav::{PERSONAL, event};
use acloud::http::Method;
use acloud::search::Entry;
use acloud::serde_json::{Value, json};

impl World {
    pub fn entries(&mut self) -> Vec<Entry> {
        while self.app.run_jobs().unwrap() > 0 {}
        let (mut all, mut after) = (Vec::new(), None);
        loop {
            let batch = self.app.search_entries(after, 100).unwrap();
            all.extend(batch.entries);
            after = batch.next;
            if after.is_none() {
                return all;
            }
        }
    }

    fn id_of(&mut self, title: &str) -> String {
        let entries = self.entries();
        let found = entries.into_iter().find(|entry| entry.title == title);
        found.map(|entry| entry.id).unwrap_or_default()
    }

    fn has(&mut self, who: (&str, &str), id: &str) -> bool {
        while self.app.run_jobs().unwrap() > 0 {}
        self.app.stand_ins().finds(who.0, id)
    }

    fn finds(&mut self, who: (&str, &str), title: &str) -> bool {
        let id = self.id_of(title);
        self.has(who, &id)
    }

    fn open(&mut self) -> String {
        self.page("/");
        self.own()
    }
}

fn meeting(w: &mut World, calendar: &str, title: &str) -> Value {
    w.create(calendar, fields(title, "2027-03-02T09:00:00"), json!([]))
}

#[test]
fn an_event_and_a_task_are_found_by_who_may_read_them() {
    let mut w = World::new();
    let own = w.open();
    meeting(&mut w, &own, "Harbour review");
    let task = json!({"calendarId": own, "uid": "3f1c1a52-6c3e-4a57-9c0e-1d2f3a4b5c6d", "wish": {"title": "Order ropes"}});
    w.call(Method::Post, "/tasks", &task);
    assert!(w.finds(ANNA, "Harbour review") && w.finds(ANNA, "Order ropes"));
    assert!(!w.finds(BEN, "Harbour review"));
    w.share(&own, "view");
    w.share_with(MIA.0, &own, "busy");
    assert!(w.finds(BEN, "Harbour review") && w.finds(BEN, "Order ropes"));
    assert!(!w.finds(MIA, "Harbour review"));
    w.share(&own, "busy");
    assert!(!w.finds(BEN, "Harbour review"));
}

#[test]
fn a_hit_leads_to_the_event_or_the_task() {
    let mut w = World::new();
    let own = w.open();
    let made = meeting(&mut w, &own, "Harbour review");
    let task = json!({"calendarId": own, "uid": "3f1c1a52-6c3e-4a57-9c0e-1d2f3a4b5c6d", "wish": {"title": "Order ropes"}});
    w.call(Method::Post, "/tasks", &task);
    let entries = w.entries();
    let path = |title: &str| &entries.iter().find(|one| one.title == title).unwrap().path;
    let uid = made["uid"].as_str().unwrap();
    assert!(path("Harbour review").starts_with(&format!("/?event={uid}&at=")));
    assert_eq!(
        path("Order ropes"),
        "/?event=3f1c1a52-6c3e-4a57-9c0e-1d2f3a4b5c6d"
    );
}

#[test]
fn a_private_event_of_a_shared_calendar_is_found_by_its_owner_alone() {
    let mut w = World::new();
    let own = w.open();
    w.share(&own, "edit");
    let secret = meeting(&mut w, &own, "Doctor");
    let id = w.id_of("Doctor");
    assert!(w.has(BEN, &id));
    w.change(&secret, "all", None, json!({"privacy": "private"}));
    assert!(!w.app.stand_ins().finds(BEN.0, &id));
    assert!(w.has(ANNA, &id));
    assert!(!w.has(BEN, &id));
}

#[test]
fn what_is_deleted_is_gone_from_the_search() {
    let mut w = World::new();
    let own = w.open();
    let made = meeting(&mut w, &own, "Harbour review");
    let id = w.id_of("Harbour review");
    assert!(w.has(ANNA, &id));
    let gone = json!({"calendarId": own, "uid": made["uid"], "scope": "all", "expectedSequence": made["sequence"]});
    w.call(Method::Post, "/events/delete", &gone);
    assert!(!w.has(ANNA, &id));
    let wanted = json!({"name": "Club", "color": "#3a7bd5"});
    let club = w.call(Method::Post, "/calendars", &wanted)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    meeting(&mut w, &club, "Regatta");
    let id = w.id_of("Regatta");
    assert!(w.has(ANNA, &id));
    w.call(Method::Delete, &format!("/calendars/{club}"), &json!({}));
    assert!(!w.has(ANNA, &id));
}

#[test]
fn what_a_phone_stored_is_found_and_a_new_name_replaces_the_old_one() {
    let mut w = World::new();
    w.open();
    let event = |title: &str| {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:phone\r\nDTSTART:20270302T090000Z\r\nSUMMARY:{title}\r\nLOCATION:Pier 4\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    };
    let path = format!("{PERSONAL}phone.ics");
    w.dav("PUT", &path, &[], &event("Sail check"));
    assert!(w.finds(ANNA, "Sail check"));
    w.dav("PUT", &path, &[], &event("Mast check"));
    assert!(!w.finds(ANNA, "Sail check"));
    let entries = w.entries();
    assert_eq!(entries.len(), 1);
    assert!(entries[0].text.contains("Pier 4"));
}

#[test]
fn a_full_calendar_gets_into_the_search_part_by_part() {
    let mut w = World::new();
    let own = w.open();
    let events: String = (0..250)
        .map(|n| format!("BEGIN:VEVENT\r\nUID:e{n}\r\nDTSTART:20270302T090000Z\r\nSUMMARY:Watch {n}\r\nEND:VEVENT\r\n"))
        .collect();
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n{events}END:VCALENDAR\r\n");
    w.call(
        Method::Post,
        &format!("/calendars/{own}/import"),
        &json!({"text": text}),
    );
    assert_eq!(w.entries().len(), 250);
    let ids = w
        .entries()
        .into_iter()
        .map(|entry| entry.id)
        .collect::<Vec<_>>();
    assert!(ids.iter().all(|id| w.app.stand_ins().finds(ANNA.0, id)));
}

#[test]
fn a_calendar_from_before_the_search_gets_in_when_only_a_phone_asks() {
    let mut w = World::new();
    w.put("rowing.ics", &event("rowing", "20260401T090000Z", ""));
    for kind in ["calendar_details", "calendar_own"] {
        w.app
            .run(|| acloud::sharing::Resource::new("calendar", kind, 1).unregister())
            .unwrap();
    }
    w.sql(r#"DELETE FROM "searched""#);
    assert!(w.entries().is_empty());

    w.propfind(PERSONAL, "1", "");

    assert_eq!(w.entries().len(), 1);
}

#[test]
fn a_part_of_the_index_is_bounded_by_the_size_of_its_events() {
    let mut w = World::new();
    w.open();
    let long = "x".repeat(300_000);
    for number in 0..4 {
        let uid = format!("long-{number}");
        let data = event(&uid, "20260401T090000Z", &format!("DESCRIPTION:{long}\r\n"));
        assert_eq!(w.put(&format!("{uid}.ics"), &data).status, 201);
    }
    let first = w.app.search_entries(None, 100).unwrap();
    assert!(first.entries.len() < 4, "{}", first.entries.len());
    assert_eq!(w.entries().len(), 4);
}

#[test]
fn a_search_that_was_half_opened_is_opened_to_the_end() {
    let mut w = World::new();
    w.put("rowing.ics", &event("rowing", "20260401T090000Z", ""));
    w.sql(r#"DELETE FROM "searched""#);

    w.page("/");

    assert_eq!(w.entries().len(), 1);
}
