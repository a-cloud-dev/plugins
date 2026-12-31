use acloud::http::Method;
use acloud::serde_json::{Value, json};
use calendar::contacts::{Birthday, BirthdayPage};

use crate::common::*;

fn told(name: &str, date: &str, age: Option<i64>) -> Birthday {
    Birthday {
        contact: 7,
        book: "contacts".to_owned(),
        uid: "u".to_owned(),
        name: name.to_owned(),
        date: date.to_owned(),
        age,
    }
}

type Asked = (String, String, Option<String>);

fn only(birthdays: Vec<Birthday>) -> BirthdayPage {
    BirthdayPage {
        birthdays,
        next: None,
    }
}

fn contacts(w: &mut World) {
    let found = move |(from, to, _): Asked| {
        let all = [
            ("Ada; Lovelace", "2027-03-02", Some(212)),
            ("Bo", "2027-03-03", None),
        ];
        let shown = all
            .iter()
            .filter(|(_, date, _)| (from.as_str()..=to.as_str()).contains(date))
            .map(|(name, date, age)| told(name, date, *age));
        Ok(only(shown.collect()))
    };
    w.app.stand_ins().peer("contacts::birthdays_from", found);
}

fn birthdays(w: &mut World) -> Vec<Value> {
    let events = w.events(1_803_800_000, 1_804_200_000);
    let is_one = |event: &Value| event["calendarId"] == "birthdays";
    events.into_iter().filter(is_one).collect()
}

#[test]
fn birthdays_of_the_own_contacts_are_a_calendar_nobody_writes_in() {
    let mut w = World::new();
    contacts(&mut w);

    let page = w.page("/");
    let found = birthdays(&mut w);

    let calendars = page["calendars"].as_array().unwrap();
    let own = calendars
        .iter()
        .find(|one| one["id"] == "birthdays")
        .unwrap();
    assert_eq!(own["name"], "Birthdays");
    assert_eq!(own["kind"], "birthdays");
    assert_eq!(own["rights"]["mayWriteAll"], false);
    assert_eq!(own["rights"]["mayWriteOwn"], false);
    assert_eq!(own["rights"]["mayAdmin"], false);
    let titles: Vec<&str> = found
        .iter()
        .map(|one| one["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["Ada; Lovelace, birthday", "Bo, birthday"]);
    assert_eq!(found[0]["start"], "2027-03-02T00:00:00");
    assert_eq!(found[0]["showWithoutTime"], true);
    assert_eq!(found[0]["freeBusyStatus"], "free");
    assert_eq!(found[0]["description"], "Turns 212");
    assert_eq!(found[1]["description"], "");
}

#[test]
fn the_switch_of_the_birthdays_is_kept() {
    let mut w = World::new();
    contacts(&mut w);

    w.call(
        Method::Put,
        "/calendars/birthdays/shown",
        &json!({"shown": false}),
    );

    let calendars = w.read("/calendars");
    let own = calendars
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["id"] == "birthdays");
    assert_eq!(own.unwrap()["isVisible"], false);
}

#[test]
fn without_contacts_there_is_no_calendar_of_birthdays() {
    let mut w = World::new();

    let calendars = w.read("/calendars");

    assert!(
        calendars
            .as_array()
            .unwrap()
            .iter()
            .all(|one| one["id"] != "birthdays")
    );
    assert!(birthdays(&mut w).is_empty());
}

#[test]
fn contacts_that_may_not_be_asked_leave_the_calendar_empty() {
    let mut w = World::new();
    let refuse = |_: Asked| Err::<BirthdayPage, _>(acloud::Error::denied());
    w.app.stand_ins().peer("contacts::birthdays_from", refuse);

    w.page("/");

    assert!(birthdays(&mut w).is_empty());
}

#[test]
fn a_birthday_says_what_it_is_in_german_too() {
    let mut w = World::new();
    contacts(&mut w);
    w.app.set_language("de");

    let found = birthdays(&mut w);

    assert_eq!(found[1]["title"], "Bo, Geburtstag");
}

#[test]
fn the_search_finds_a_birthday_and_says_that_it_is_one() {
    let mut w = World::new();
    let next = |(from, ..): Asked| Ok::<_, acloud::Error>(only(vec![told("Cara", &from, None)]));
    w.app.stand_ins().peer("contacts::birthdays_from", next);

    let found = w.read("/search?q=cara");
    let other = w.read("/search?q=dora");

    assert_eq!(found[0]["title"], "Cara, birthday");
    assert_eq!(found[0]["calendarId"], "birthdays");
    assert_eq!(other, json!([]));
}

#[test]
fn a_birthday_leads_to_its_contact() {
    let mut w = World::new();
    contacts(&mut w);

    let found = birthdays(&mut w);

    let links: Vec<&Value> = found[0]["links"].as_object().unwrap().values().collect();
    let href = links[0]["href"].as_str().unwrap();
    assert!(href.starts_with("https://"), "{href}");
    assert!(href.ends_with("/apps/contacts/c/7"), "{href}");
    assert_eq!(links[0]["title"], "Open contact");
}

const CROWD: usize = 2_500;
const A_PAGE: usize = 1_000;

fn crowd(w: &mut World) {
    let page = |(_, _, next): Asked| {
        let from: usize = next.map_or(0, |next| next.parse().unwrap());
        let to = (from + A_PAGE).min(CROWD);
        let named = |n: usize| told(&format!("Pia{n:04} Berg"), "2027-03-02", None);
        Ok::<_, acloud::Error>(BirthdayPage {
            birthdays: (from..to).map(named).collect(),
            next: (to < CROWD).then(|| to.to_string()),
        })
    };
    w.app.stand_ins().peer("contacts::birthdays_from", page);
}

#[test]
fn every_birthday_and_every_event_comes_when_there_are_very_many() {
    let mut w = World::new();
    crowd(&mut w);
    let own = w.own();
    w.create(&own, fields("Harbour", "2027-03-02T09:00:00"), json!([]));

    let (mut titles, mut after, mut pages) = (Vec::new(), String::new(), 0);
    loop {
        let path = format!("/events?from=1803800000&to=1804200000{after}");
        let page = w.read(&path);
        let events = page["events"].as_array().unwrap().iter();
        titles.extend(events.map(|one| one["title"].as_str().unwrap().to_owned()));
        pages += 1;
        assert!(pages < 100, "it never ends");
        match page["next"].as_str() {
            Some(next) => after = format!("&after={next}"),
            None => break,
        }
    }

    let count = titles.len();
    titles.sort();
    titles.dedup();
    assert_eq!((titles.len(), count), (CROWD + 1, CROWD + 1));
}

#[test]
fn the_search_finds_the_last_of_very_many_birthdays() {
    let mut w = World::new();
    crowd(&mut w);

    let found = w.read("/search?q=pia2499");

    assert_eq!(found[0]["title"], "Pia2499 Berg, birthday");
}
