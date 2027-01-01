use acloud::db;
use acloud::farewell::GivenTo;
use acloud::http::Method;
use acloud::serde_json::json;

use crate::common::*;

const FROM: i64 = 1_803_800_000;
const TO: i64 = 1_804_200_000;

fn left(w: &mut World, given_to: GivenTo) -> String {
    let calendar = w.own();
    for (title, privacy) in [("Harbour review", "public"), ("Doctor", "private")] {
        let mut told = fields(title, "2027-03-02T09:00:00");
        told["privacy"] = json!(privacy);
        w.create(&calendar, told, json!([]));
    }
    w.entries();
    w.gone(ANNA.0, given_to);
    let left = w.app.stand_ins().left();
    let left: Vec<_> = left.iter().map(|one| (&*one.kind, &*one.id)).collect();
    assert_eq!(left, [("calendar", calendar.as_str())]);
    calendar
}

fn team() -> GivenTo {
    GivenTo::TeamFolder("5".to_owned())
}

fn owners(w: &mut World) -> Vec<(String,)> {
    let owners = r#"SELECT "owner" FROM "calendar" WHERE "owner" <> 'ben' ORDER BY "id""#;
    w.app.run(|| db::statement(owners).rows()).unwrap()
}

fn titles(w: &mut World) -> Vec<String> {
    let events = w.events(FROM, TO);
    let title = |event: &acloud::serde_json::Value| event["title"].as_str().map(str::to_owned);
    let mut found: Vec<String> = events.iter().filter_map(title).collect();
    found.sort();
    found
}

#[test]
fn a_left_calendar_belongs_to_whom_an_administrator_names() {
    let mut w = World::new();
    let calendar = left(&mut w, team());

    w.app.hand_over_left("calendar", &calendar, MIA.0).unwrap();

    assert_eq!(owners(&mut w), [(MIA.0.to_owned(),)]);
    while w.app.run_jobs().unwrap() > 0 {}
    w.act(MIA);
    w.visit(Method::Get, "/", &json!({}));
    assert_eq!(titles(&mut w), ["Doctor", "Harbour review"]);
    let found = w.entries();
    let mut is_found = |title: &str| {
        let one = found.iter().find(|one| one.title == title);
        one.is_some_and(|one| w.app.stand_ins().finds(MIA.0, &one.id))
    };
    assert!(is_found("Doctor") && is_found("Harbour review"));
    let kept = r#"SELECT count(*) FROM "orphan""#;
    let kept = w.app.run(|| db::statement(kept).one::<(i64,)>());
    assert_eq!(kept.unwrap(), Some((0,)));
}

#[test]
fn a_left_calendar_goes_when_an_administrator_deletes_it() {
    let mut w = World::new();
    let calendar = left(&mut w, team());

    w.app.delete_left("calendar", &calendar).unwrap();

    assert_eq!(owners(&mut w), []);
}

#[test]
fn a_calendar_for_somebody_who_is_away_waits_for_an_administrator() {
    let mut w = World::new();
    w.app.stand_ins().send_away(MIA.0);
    let calendar = left(&mut w, GivenTo::Person(MIA.0.to_owned()));
    assert_eq!(owners(&mut w), [(ANNA.0.to_owned(),)]);
    w.app.hand_over_left("calendar", &calendar, BEN.0).unwrap();
    assert_eq!(owners(&mut w), []);
}
