use crate::common::*;
use acloud::Timestamp;
use acloud::http::Method;
use acloud::serde_json::{Value, json};

const DAY: i64 = 86_400;

fn titles(page: &Value) -> Vec<&str> {
    let events = page["drawn"]["range"]["events"].as_array().unwrap();
    events
        .iter()
        .map(|one| one["title"].as_str().unwrap())
        .collect()
}

#[test]
fn the_page_brings_its_first_events_and_tasks() {
    let mut w = World::new();
    let own = w.own();
    let now = Timestamp::now().unix_micros() / 1_000_000;
    w.create(&own, fields("Near", &local(now + 2 * DAY)), json!([]));
    w.create(
        &own,
        fields("In a month", &local(now + 35 * DAY)),
        json!([]),
    );
    w.create(&own, fields("Far", &local(now + 90 * DAY)), json!([]));
    let page = w.page("/");
    assert_eq!(titles(&page), ["Near"]);
    assert!(page["drawn"]["from"].as_i64().unwrap() < now - 14 * DAY);
    assert!(page["drawn"]["to"].as_i64().unwrap() > now + 20 * DAY);
    assert_eq!(page["tasks"], json!([]));
    let mut settings = page["settings"].clone();
    settings["defaultView"] = json!("month");
    w.call(Method::Put, "/settings", &settings);
    let mut wide = titles(&w.page("/"))
        .into_iter()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    wide.sort();
    assert_eq!(wide, ["In a month", "Near"]);
}

#[test]
fn the_page_brings_nothing_of_a_calendar_that_is_not_shared() {
    let mut w = World::new();
    let own = w.own();
    let now = Timestamp::now().unix_micros() / 1_000_000;
    w.create(&own, fields("Private talk", &local(now + DAY)), json!([]));
    w.act(BEN);
    assert_eq!(titles(&w.page("/")), Vec::<&str>::new());
}

#[test]
fn the_view_of_the_phone_is_remembered_and_a_foreign_one_refused() {
    let mut w = World::new();
    let mut settings = w.page("/")["settings"].clone();
    assert_eq!(settings["phoneView"], "3days");
    settings["phoneView"] = json!("week");
    w.call(Method::Put, "/settings", &settings);
    assert_eq!(w.page("/")["settings"]["phoneView"], "week");
    settings["phoneView"] = json!("decade");
    assert!(w.refused(Method::Put, "/settings", &settings));
}

#[test]
fn the_height_of_an_hour_is_remembered_within_its_limits() {
    let mut w = World::new();
    let mut settings = w.page("/")["settings"].clone();
    assert_eq!(settings["hourHeight"], 48);
    settings["hourHeight"] = json!(72);
    w.call(Method::Put, "/settings", &settings);
    assert_eq!(w.page("/")["settings"]["hourHeight"], 72);
    settings["hourHeight"] = json!(300);
    assert!(w.refused(Method::Put, "/settings", &settings));
}

#[test]
fn a_date_far_out_of_range_in_the_address_shows_the_nearest_valid_one() {
    let mut w = World::new();
    let first = -30_610_224_000_i64;
    let last = 253_370_764_800_i64;
    for (asked, shown) in [
        ("1804200000", json!(1_804_200_000)),
        ("9999999999999999", json!(last)),
        ("-9223372036854775808", json!(first)),
        ("99999999999999999999999", json!(last)),
        ("-99999999999999999999999", json!(first)),
        ("tomorrow", json!(null)),
        ("", json!(null)),
    ] {
        let page = w.page(&format!("/?at={asked}"));
        assert_eq!(page["asked"]["at"], shown, "{asked}");
    }
}
