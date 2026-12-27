use acloud::db;
use acloud::http::Method;
use acloud::serde_json::{Value, json};

use crate::common::*;
use crate::dav::{PERSONAL, Reply, event};

const CLUB: &str = "https://calendar.google.com/club.ics";
const EARLY: i64 = 1_772_323_200;
const LATE: i64 = 1_775_001_600;
const DAYS: &str = "https://openholidaysapi.org/PublicHolidays?countryIsoCode=DE";
const SCHOOL: &str = "https://openholidaysapi.org/SchoolHolidays?countryIsoCode=DE";

fn feed(uids: &[&str]) -> String {
    let events: String = uids
        .iter()
        .map(|uid| {
            let whole = event(
                uid,
                "20260310T090000Z",
                "ATTENDEE:mailto:anna@example.org\r\n",
            );
            let (_, rest) = whole.split_once("BEGIN:VEVENT").unwrap();
            let (body, _) = rest.split_once("END:VCALENDAR").unwrap();
            format!("BEGIN:VEVENT{body}")
        })
        .collect();
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-CALNAME:Rowing club\r\n{events}END:VCALENDAR\r\n"
    )
}

fn wanted(address: &str) -> Value {
    json!({"name": "", "color": "#3d9a5b", "address": address})
}

impl World {
    fn replies(&mut self, url: &str, status: u16, body: &str) {
        self.app.stand_ins().answer(url, status, body);
    }

    fn subscribe(&mut self, wanted: &Value) -> Value {
        self.call(Method::Post, "/feeds", wanted)
    }

    fn feed_of(&mut self, id: &Value) -> Value {
        let all = self.read("/calendars");
        let all = all.as_array().unwrap().iter();
        all.clone().find(|one| one["id"] == *id).unwrap().clone()
    }

    fn kept_events(&mut self) -> i64 {
        let count = r#"SELECT count(*) FROM "event""#;
        let found = self.app.run(|| db::statement(count).one::<(i64,)>());
        found.unwrap().unwrap().0
    }

    fn all_due(&mut self) {
        self.app
            .run(|| db::statement(r#"UPDATE "feed" SET "due" = 0"#).execute())
            .unwrap();
        self.app.run_job("look_at_feeds", "").unwrap();
        while self.app.run_jobs().unwrap() > 0 {}
    }

    fn shown_titles(&mut self) -> Vec<String> {
        let found = self.events(EARLY, LATE);
        let mut titles: Vec<String> = found
            .iter()
            .map(|one| one["title"].as_str().unwrap().to_owned())
            .collect();
        titles.sort();
        titles
    }
}

#[test]
fn a_calendar_is_subscribed_by_its_address_and_follows_it() {
    let mut w = World::new();
    w.replies(CLUB, 200, &feed(&["a", "b"]));
    let made = w.subscribe(&wanted("webcal://calendar.google.com/club.ics"));
    let calendar = made["calendar"].clone();
    assert_eq!(calendar["name"], "Rowing club");
    assert_eq!(calendar["feed"]["address"], CLUB);
    assert_eq!(w.shown_titles(), ["Event a", "Event b"]);

    w.replies(CLUB, 200, &feed(&["b", "c"]));
    w.all_due();
    assert_eq!(w.shown_titles(), ["Event b", "Event c"]);
    assert!(w.read("/trash")["thrown"].as_array().unwrap().is_empty());
}

#[test]
fn nobody_writes_into_a_subscribed_calendar() {
    let mut w = World::new();
    w.replies(CLUB, 200, &feed(&["a"]));
    let calendar = w.subscribe(&wanted(CLUB))["calendar"].clone();
    assert_eq!(calendar["rights"]["mayWriteAll"], false);
    assert_eq!(calendar["rights"]["mayDelete"], true);
    let id = calendar["id"].as_str().unwrap().to_owned();

    let input = json!({"calendarId": id, "fields": fields("Mine", "2026-03-02T09:00:00"), "recurrenceRules": []});
    assert!(w.refused(Method::Post, "/events", &input));
    let held = w.events(EARLY, LATE).remove(0);
    let gone = json!({"calendarId": id, "uid": held["uid"], "scope": "all", "recurrenceId": null, "expectedSequence": held["sequence"]});
    assert!(w.refused(Method::Post, "/events/delete", &gone));
    let text = json!({"text": feed(&["x"])});
    assert!(w.refused(Method::Post, &format!("/calendars/{id}/import"), &text));

    let home = PERSONAL.replace("personal/", "");
    let listed = w.dav("PROPFIND", &home, &[("depth", "1")], "");
    let listed = listed.text();
    let other = listed
        .split("<d:response>")
        .find(|part| part.contains("Rowing club"));
    assert!(!other.unwrap().contains("<d:write/>"));
    let address = other.unwrap().split("<d:href>").nth(1).unwrap();
    let address = address.split("</d:href>").next().unwrap().to_owned();
    let data = event("mine", "20260310T090000Z", "");
    let refused = w.dav("PUT", &format!("{address}mine.ics"), &[], &data);
    assert_eq!(refused.status, 403);
    assert_eq!(w.shown_titles(), ["Event a"]);
}

#[test]
fn what_stands_in_a_subscribed_calendar_makes_nobody_busy() {
    let mut w = World::new();
    w.replies(CLUB, 200, &feed(&["a"]));
    w.subscribe(&wanted(CLUB));
    let busy = w.read(&format!("/busy?people=anna&from={EARLY}&to={LATE}"));
    assert_eq!(busy[0]["intervals"], json!([]), "{busy}");
}

#[test]
fn an_address_that_does_not_answer_says_why() {
    let mut w = World::new();
    let trouble = |w: &mut World, address: &str| w.subscribe(&wanted(address))["trouble"].clone();
    assert_eq!(
        trouble(&mut w, "https://other.example.org/a.ics"),
        "refused"
    );
    w.replies(CLUB, 404, "gone");
    assert_eq!(trouble(&mut w, CLUB), "missing");
    w.replies(CLUB, 200, "<html>");
    assert_eq!(trouble(&mut w, CLUB), "unreadable");
    assert!(w.refused(Method::Post, "/feeds", &wanted("no address")));
    assert_eq!(w.read("/calendars").as_array().unwrap().len(), 1);

    w.app
        .stand_ins()
        .server("calendars", "other.example.org", 443);
    w.replies("https://other.example.org/", 200, &feed(&["a"]));
    assert_eq!(
        trouble(&mut w, "https://other.example.org/a.ics"),
        Value::Null
    );
}

#[test]
fn a_calendar_that_fails_later_keeps_its_events_and_says_so() {
    let mut w = World::new();
    w.replies(CLUB, 200, &feed(&["a"]));
    let id = w.subscribe(&wanted(CLUB))["calendar"]["id"].clone();
    w.replies(CLUB, 500, "down");
    w.all_due();
    assert_eq!(w.shown_titles(), ["Event a"]);
    assert_eq!(w.feed_of(&id)["feed"]["failed"], "missing");

    w.replies(CLUB, 200, &feed(&["b"]));
    let address = format!("/feeds/{}/read", id.as_str().unwrap());
    w.call(Method::Post, &address, &json!({}));
    assert_eq!(w.feed_of(&id)["feed"]["failed"], "");
    assert_eq!(w.shown_titles(), ["Event b"]);
    w.act(BEN);
    assert!(w.refused(Method::Post, &address, &json!({})));
}

#[test]
fn a_large_calendar_arrives_in_steps() {
    let mut w = World::new();
    let uids: Vec<String> = (0..1_050).map(|number| format!("n{number}")).collect();
    let uids: Vec<&str> = uids.iter().map(String::as_str).collect();
    w.replies(CLUB, 200, &feed(&uids));
    let id = w.subscribe(&wanted(CLUB))["calendar"]["id"].clone();
    assert_eq!(w.kept_events(), 200);
    assert_eq!(w.app.run_jobs().unwrap(), 3);
    assert_eq!(w.kept_events(), 1_050);
    let address = format!("/calendars/{}", id.as_str().unwrap());
    w.visit(Method::Delete, &address, &json!({}));
    assert!(w.events(EARLY, LATE).is_empty());
}

fn heavy(bytes: usize) -> (String, i64) {
    let line = format!("DESCRIPTION:{}\r\nEND:VEVENT", "x".repeat(2_000));
    let one = feed(&["n0000"]).len() + line.len();
    let uids: Vec<String> = (0..=bytes / (one - 100))
        .map(|at| format!("n{at}"))
        .collect();
    let uids: Vec<&str> = uids.iter().map(String::as_str).collect();
    let text = feed(&uids).replace("END:VEVENT", &line);
    (text, i64::try_from(uids.len()).unwrap())
}

#[test]
fn a_calendar_of_many_mebibytes_is_followed_whole() {
    for bytes in [1 << 20, 5 << 20, 7 << 20] {
        let mut w = World::new();
        let (text, count) = heavy(bytes);
        assert!(text.len() > bytes * 9 / 10 && text.len() < 8 << 20);
        w.replies(CLUB, 200, &text);
        let made = w.subscribe(&wanted(CLUB));
        assert_eq!(made["trouble"], Value::Null, "{bytes}");
        while w.app.run_jobs().unwrap() > 0 {}
        assert_eq!(w.kept_events(), count, "{bytes}");
        w.replies(CLUB, 200, &feed(&["n0"]));
        w.all_due();
        assert_eq!(w.kept_events(), 1);
    }
}

#[test]
fn a_calendar_beyond_the_most_is_refused_with_its_reason() {
    let mut w = World::new();
    w.replies(CLUB, 200, &heavy(15 << 20).0);
    assert_eq!(w.subscribe(&wanted(CLUB))["trouble"], "large");
}

#[test]
fn a_broken_event_does_not_keep_the_others_of_a_subscription_away() {
    let mut w = World::new();
    let bad = feed(&["a", "b"]).replace("SUMMARY:Event a", "SUMMARY Event a");
    w.replies(CLUB, 200, &bad);
    w.subscribe(&wanted(CLUB));
    assert_eq!(w.shown_titles(), ["Event b"]);
}

#[test]
fn the_holidays_of_a_region_stand_in_a_calendar() {
    let mut w = World::new();
    let public = json!([
        {"id": "1", "startDate": "2026-03-06", "endDate": "2026-03-06", "name": [{"language": "DE", "text": "Tag der Boote"}, {"language": "EN", "text": "Day of Boats"}], "regionalScope": "National", "nationwide": true},
        {"id": "2", "startDate": "2026-03-08", "endDate": "2026-03-08", "name": [{"language": "DE", "text": "Frauentag"}], "regionalScope": "Regional", "nationwide": false, "subdivisions": [{"code": "DE-MV", "shortName": "MV"}, {"code": "DE-BE", "shortName": "BE"}]}
    ]);
    let school = json!([{"id": "3", "startDate": "2026-03-30", "endDate": "2026-04-10", "name": [{"language": "EN", "text": "Easter holidays"}], "regionalScope": "Regional", "nationwide": false, "subdivisions": [{"code": "DE-BE", "shortName": "BE"}]}]);
    w.replies(DAYS, 200, &public.to_string());
    w.replies(SCHOOL, 200, &school.to_string());
    let all = json!({"name": "Holidays in Germany", "color": "#3d9a5b", "country": "DE"});
    let id = w.subscribe(&all)["calendar"]["id"].clone();
    assert_eq!(w.shown_titles(), ["Day of Boats", "Frauentag (regional)"]);
    let found = w.events(EARLY, LATE);
    let regional = found
        .iter()
        .find(|one| one["start"] == "2026-03-08T00:00:00");
    let regional = regional.unwrap();
    assert_eq!(regional["description"], "BE, MV");
    assert_eq!(regional["freeBusyStatus"], "free");
    let address = format!("/calendars/{}", id.as_str().unwrap());
    w.visit(Method::Delete, &address, &json!({}));

    let berlin = json!({"name": "Berlin", "color": "#3d9a5b", "country": "DE", "region": "DE-BE", "school": true});
    w.subscribe(&berlin);
    assert_eq!(
        w.shown_titles(),
        ["Day of Boats", "Easter holidays", "Frauentag"]
    );
}

#[test]
fn countries_without_regions_come_from_the_other_service() {
    let mut w = World::new();
    let found = json!([{"date": "2026-03-17", "localName": "Lá Fhéile Pádraig", "name": "Saint Patrick's Day", "counties": ["GB-NIR"]}]);
    w.replies(
        "https://date.nager.at/api/v3/PublicHolidays/",
        200,
        &found.to_string(),
    );
    let wanted = json!({"name": "Britain", "color": "#3d9a5b", "country": "GB"});
    w.subscribe(&wanted);
    assert_eq!(w.shown_titles(), ["Saint Patrick's Day (regional)"]);
    assert_eq!(w.read("/feeds/regions?country=GB"), json!([]));
}
