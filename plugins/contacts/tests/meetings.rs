use crate::kit::Kit;
use acloud::Timestamp;
use acloud::serde_json::{Value, json};
use contacts::calendar::{Attendee, Dated};

const HOUR: i64 = 3600;
const DAY: i64 = 24 * HOUR;

fn dated(uid: &str, title: &str, guest: &str, start: i64) -> Dated {
    Dated {
        uid: uid.to_owned(),
        key: None,
        calendar: "1".to_owned(),
        title: title.to_owned(),
        place: "Pier 4".to_owned(),
        guests: vec![Attendee {
            name: String::new(),
            address: guest.to_owned(),
        }],
        start,
        end: start + HOUR,
        whole_day: false,
        busy_only: false,
    }
}

fn holds(kit: &mut Kit, dates: Vec<Dated>) {
    kit.app.stand_ins().peer(
        "calendar::between",
        move |(app, from, to): (String, i64, i64)| {
            assert_eq!(app, "contacts");
            assert!(to - from < 14 * 28 * DAY);
            Ok(dates.clone())
        },
    );
}

fn mira(kit: &mut Kit) -> i64 {
    let emails = json!([{"label": "home", "value": "Mira@example.com"}]);
    kit.create(json!({"name": "Mira Holm", "emails": emails}))
}

fn titles(found: &Value) -> Vec<&str> {
    let rows = found.as_array().map(Vec::as_slice).unwrap_or_default();
    rows.iter()
        .filter_map(|one| one["title"].as_str())
        .collect()
}

#[test]
fn the_next_and_last_meetings_with_a_person_are_shown_a_series_once() {
    let mut kit = Kit::start();
    let id = mira(&mut kit);
    let now = Timestamp::now().unix_seconds();
    holds(
        &mut kit,
        vec![
            dated("old", "Launch", "mira@example.com", now - 40 * DAY),
            dated("week", "Rowing", "mira@example.com", now - 5 * DAY),
            dated("run", "Harbour walk", "MIRA@example.com", now - HOUR / 2),
            dated("week", "Rowing", "mira@example.com", now + 2 * DAY),
            dated("week", "Rowing", "mira@example.com", now + 9 * DAY),
            dated("else", "Dentist", "tom@example.com", now + DAY),
            dated("late", "Regatta", "mira@example.com", now + 30 * DAY),
        ],
    );
    let found = kit.data(&format!("/c/{id}/meetings"));
    assert_eq!(
        titles(&found["coming"]),
        ["Harbour walk", "Rowing", "Regatta"]
    );
    assert_eq!(titles(&found["past"]), ["Rowing", "Launch"]);
    assert_eq!(found["coming"][0]["place"], "Pier 4");
    let other = kit.ben().get(&format!("/c/{id}/meetings"));
    assert_eq!(other, acloud::pages::Answer::NotFound);
}

#[test]
fn without_a_calendar_a_contact_has_no_meetings_and_no_error() {
    let mut kit = Kit::start();
    let id = mira(&mut kit);
    let found = kit.data(&format!("/c/{id}/meetings"));
    assert_eq!(found, json!({"coming": [], "past": []}));
}

#[test]
fn a_colleague_is_found_in_a_meeting_by_the_name_of_the_account() {
    let mut kit = Kit::start();
    kit.app
        .stand_ins()
        .confirm_address("2", "ben.cole@example.org");
    let mut make = |name: &str, address: &str| {
        let emails = json!([{"label": "work", "value": address}]);
        kit.create(json!({"name": name, "emails": emails}))
    };
    let ben = make("Ben Cole", "Ben.Cole@example.org");
    let guessed = make("Somebody", "ben@example.org");
    let now = Timestamp::now().unix_seconds();
    holds(&mut kit, vec![dated("crew", "Crew", "ben", now + DAY)]);
    let found = kit.data(&format!("/c/{ben}/meetings"));
    assert_eq!(titles(&found["coming"]), ["Crew"]);
    let found = kit.data(&format!("/c/{guessed}/meetings"));
    assert!(titles(&found["coming"]).is_empty());
}
