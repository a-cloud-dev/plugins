use acloud::Error;
use acloud::db;
use acloud::farewell::GivenTo;
use acloud::http::Method;
use acloud::serde_json::{Value, from_str, json};

use crate::common::*;

#[path = "../../../kit/marked.rs"]
mod marked;

const EARLIER: &str = include_str!("../migrations/0017_leftovers.sql");

fn used(w: &mut World) -> String {
    let shared = w.own();
    w.share(&shared, "view");
    w.share_with(MIA.0, &shared, "view");
    for person in [BEN, MIA] {
        w.act(person);
        let settings = w.page("/")["settings"].clone();
        w.call(Method::Put, "/settings", &settings);
    }
    shared
}

fn tables_with(w: &mut World, person: &str) -> Vec<String> {
    let schema: Value = from_str(include_str!("../migrations/schema.json")).unwrap();
    let tables = schema["tables"].as_array().unwrap();
    let owned = tables.iter().flat_map(|table| {
        let columns = table["columns"].as_array().unwrap().iter();
        let owner = columns.filter_map(|column| column["name"].as_str());
        let owner = owner.filter(|name| ["person", "owner"].contains(name));
        owner.map(|owner| (table["name"].as_str().unwrap(), owner))
    });
    let owned: Vec<(&str, &str)> = owned.collect();
    let left = w.app.run(|| {
        let mut left = Vec::new();
        for (table, owner) in owned {
            let count = format!(r#"SELECT count(*) FROM "{table}" WHERE "{owner}" = $1"#);
            let count = db::statement(count.leak()).bind(person.to_owned());
            if count.one::<(i64,)>()? != Some((0,)) {
                left.push(table.to_owned());
            }
        }
        Ok::<_, Error>(left)
    });
    left.unwrap()
}

#[test]
fn settings_and_colours_go_with_the_person_and_only_theirs() {
    let mut w = World::new();
    used(&mut w);
    let before = tables_with(&mut w, MIA.0);
    assert_eq!(tables_with(&mut w, BEN.0), before);
    assert_eq!(before, ["calendar", "colour", "preference"]);

    w.gone(BEN.0, GivenTo::Nobody);

    assert_eq!(tables_with(&mut w, BEN.0), [""; 0]);
    assert_eq!(tables_with(&mut w, MIA.0), before);
}

#[test]
fn the_kept_file_of_a_subscribed_calendar_is_released() {
    let mut w = World::new();
    let shared = w.own();
    let blob = w
        .app
        .stand_ins()
        .attach("calendar.ics", "text/calendar", b"x");
    let blob = blob.id;
    let kept = blob.clone();
    let feed = r#"INSERT INTO "feed" ("calendar", "address", "language", "body", "place", "failed", "read", "due")
        VALUES ($1, 'https://example.org/a.ics', 'en', $2, 0, '', 0, 0)"#;
    let held = w.app.run(|| {
        acloud::blobs::keep(&kept)?;
        let calendar: acloud::Id = shared.parse().unwrap();
        db::statement(feed).bind(calendar).bind(kept).execute()
    });
    held.unwrap();
    let is_kept = |w: &mut World| w.app.stand_ins().blob(&blob).is_some_and(|(_, kept)| kept);
    w.gone(BEN.0, GivenTo::Nobody);
    assert!(is_kept(&mut w));

    w.gone(ANNA.0, GivenTo::Nobody);

    assert!(!is_kept(&mut w));
}

fn in_the_calendar(w: &mut World, title: &str) -> String {
    let shared = w.own();
    w.create(&shared, fields(title, "2027-03-02T09:00:00"), json!([]));
    shared
}

fn titles(w: &mut World, who: (&str, &str)) -> Vec<String> {
    w.act(who);
    let events = w.events(1_803_800_000, 1_804_200_000);
    let title = |event: &Value| event["title"].as_str().unwrap_or_default().to_owned();
    events.iter().map(title).collect()
}

#[test]
fn the_calendars_of_a_person_go_to_whoever_was_chosen() {
    let mut w = World::new();
    w.act(BEN);
    w.own();
    w.act(ANNA);
    in_the_calendar(&mut w, "Harbour review");

    w.gone(ANNA.0, GivenTo::Person(BEN.0.to_owned()));

    assert_eq!(titles(&mut w, BEN), ["Harbour review"]);
    assert_eq!(tables_with(&mut w, ANNA.0), [""; 0]);
    let entries = w.entries();
    let found = entries
        .iter()
        .find(|one| one.title == "Harbour review")
        .unwrap();
    assert!(w.app.stand_ins().finds(BEN.0, &found.id));
}

#[test]
fn a_calendar_others_use_stays_with_them_and_an_unused_one_goes() {
    let mut w = World::new();
    let shared = in_the_calendar(&mut w, "Harbour review");
    w.share(&shared, "edit");
    w.act(MIA);
    let alone = in_the_calendar(&mut w, "Dentist");
    assert_ne!(shared, alone);

    w.gone(MIA.0, GivenTo::Nobody);
    w.gone(ANNA.0, GivenTo::Nobody);

    assert_eq!(titles(&mut w, BEN), ["Harbour review"]);
    let left = w
        .app
        .run(|| db::statement(r#"SELECT count(*) FROM "event""#).one::<(i64,)>());
    assert_eq!(left.unwrap(), Some((1,)));
}

fn mended(w: &mut World) {
    for statement in EARLIER.split(';').filter(|text| !text.trim().is_empty()) {
        w.app.run(|| db::statement(statement).execute()).unwrap();
    }
}

#[test]
fn what_people_removed_earlier_left_behind_goes() {
    let mut w = World::new();
    used(&mut w);
    let before = tables_with(&mut w, MIA.0);
    w.sql(r#"DELETE FROM "calendar" WHERE "owner" = 'ben'"#);
    assert_eq!(tables_with(&mut w, BEN.0), ["colour", "preference"]);

    mended(&mut w);

    assert_eq!(tables_with(&mut w, BEN.0), [""; 0]);
    assert_eq!(tables_with(&mut w, MIA.0), before);
}

#[test]
fn whoever_is_in_doubt_or_switched_off_keeps_the_settings() {
    let mut w = World::new();
    used(&mut w);
    let before = tables_with(&mut w, MIA.0);
    w.sql(r#"DELETE FROM "calendar" WHERE "owner" = 'ben'"#);
    w.sql(r#"DELETE FROM "colour" WHERE "person" = 'ben'"#);
    w.app.stand_ins().people.clear();

    mended(&mut w);

    assert_eq!(tables_with(&mut w, BEN.0), ["preference"]);
    assert_eq!(tables_with(&mut w, MIA.0), before);
}

#[test]
fn every_row_marked_to_go_goes_with_the_person() {
    let mut w = World::new();
    let apart = marked::Apart {
        values: &[
            ("orphan.grantee", "u:{person}"),
            (
                "export.state",
                r#"{"is_packed": false, "entries": 0, "sheets": []}"#,
            ),
        ],
        ..Default::default()
    };
    marked::all_marked_rows_go(&mut w.app, ["2", "3"], &apart, |app| {
        app.stand_ins().remove_person("2", GivenTo::Nobody);
        app.deliver(acloud::events::platform::PERSON_REMOVED, "2")
            .expect("it is heard");
        app.run_jobs().expect("the jobs run");
    })
    .expect("every table is asked");
}
