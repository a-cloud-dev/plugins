use crate::common::*;
use acloud::http::Method;
use acloud::pages::Answer;
use acloud::serde_json::{Value, json};
use acloud::sharing::Grantee;

fn wanted(calendar: &str) -> Value {
    json!({
        "calendarId": calendar, "title": "Offer", "isAllDay": false,
        "startDate": "2027-03-02", "startTime": "14:00", "endDate": "2027-03-02", "endTime": "15:00",
        "timeZone": "Europe/Berlin", "place": "Harbour", "text": "As said",
        "guests": [BEN.0, "kim@example.com"], "files": [],
        "about": {"title": "Offer for Lena", "to": "/apps/mail/7"}
    })
}

fn way(answer: Answer) -> Option<String> {
    match answer {
        Answer::Redirect(path) => Some(path),
        _ => None,
    }
}

#[test]
fn a_begun_event_is_made_with_its_guests_files_and_way_back_only_when_saved() {
    let mut w = World::new();
    let own = w.own();
    let file = {
        let mut stand_ins = w.app.stand_ins();
        let file = stand_ins.add_file(None, "Offer.pdf", b"x");
        stand_ins.share_file(&file, Grantee::User(ANNA.0.to_owned()), false);
        stand_ins.give_file(ANNA.0, &file, false);
        file
    };
    let mut body = wanted(&own);
    body["files"] = json!([file]);
    let path = way(w.visit(Method::Post, "/begin/event", &body)).unwrap();
    assert!(path.starts_with("/?event="), "{path}");

    let events = w.events(1_803_800_000, 1_804_200_000);
    assert_eq!(events.len(), 1);
    let (title, links) = (&events[0]["title"], &events[0]["links"]);
    assert_eq!(title, "Offer");
    assert_eq!(links[format!("/f/{file}")]["title"], "Offer.pdf");
    assert_eq!(links["/apps/mail/7"]["title"], "Offer for Lena");
    let people = events[0]["participants"].as_object().unwrap();
    assert!(people.contains_key("kim@example.com"));
    assert_eq!(people.len(), 3);
}

#[test]
fn a_whole_day_lasts_to_its_end() {
    let mut w = World::new();
    let own = w.own();
    let mut body = wanted(&own);
    body["isAllDay"] = json!(true);
    body["endDate"] = json!("2027-03-04");
    body["guests"] = json!([]);
    body["about"] = json!({"title": "Out", "to": "https://elsewhere.example"});
    assert!(way(w.visit(Method::Post, "/begin/event", &body)).is_some());
    let events = w.events(1_803_800_000, 1_804_600_000);
    assert_eq!(events[0]["duration"], "P3D");
    assert_eq!(events[0]["showWithoutTime"], true);
    assert_eq!(events[0]["links"], json!({}));
}

#[test]
fn a_begun_task_keeps_the_way_back_and_takes_no_day_that_was_not_given() {
    let mut w = World::new();
    let own = w.own();
    let body = json!({
        "calendarId": own, "uid": "3f1c1a52-6c3e-4a57-9c0e-1d2f3a4b5c6d", "title": "Answer", "text": "",
        "dueDate": "", "dueTime": "", "timeZone": "Europe/Berlin",
        "about": {"title": "Offer for Lena", "to": "/apps/mail/7"}
    });
    assert!(way(w.visit(Method::Post, "/begin/task", &body)).is_some());
    let tasks = w.read("/tasks");
    assert_eq!(tasks[0]["due"], Value::Null);
    assert_eq!(
        tasks[0]["about"],
        json!({"title": "Offer for Lena", "to": "/apps/mail/7"})
    );
}
