use crate::kit::Office;
use acloud::prelude::Json;
use acloud::serde_json::{Value, json};

fn found(office: &mut Office, query: &str) -> Vec<String> {
    let encoded = query
        .replace('%', "%25")
        .replace(' ', "+")
        .replace('#', "%23")
        .replace('"', "%22");
    let shown = office.props(&format!("/search?query={encoded}"));
    let hits = shown["hits"].as_array().cloned().unwrap_or_default();
    let text = |hit: &Value| hit["message"]["text"].as_str().map(str::to_owned);
    hits.iter().filter_map(text).collect()
}

#[test]
fn the_modifiers_narrow_the_search() {
    let mut office = Office::start();
    let watch = office.room("watch", &["ada", "cleo"]);
    office.heard("ben", "Crane one is broken");
    office.heard("ada", "Crane two works https://example.org");
    office.heard_in(&watch, "cleo", "Crane three hums");

    assert_eq!(found(&mut office, "crane").len(), 3);
    assert_eq!(
        found(&mut office, "crane from:@ben"),
        ["Crane one is broken"]
    );
    assert_eq!(found(&mut office, "crane from:me has:link").len(), 1);
    assert_eq!(found(&mut office, "crane in:#watch"), ["Crane three hums"]);
    assert_eq!(found(&mut office, "crane -in:watch -broken").len(), 1);
    assert_eq!(found(&mut office, "\"one is\""), ["Crane one is broken"]);
    assert_eq!(found(&mut office, "crane before:2001-01-01").len(), 0);
    assert_eq!(found(&mut office, "crane after:2001-01-01").len(), 3);
    assert_eq!(
        found(&mut office, "in:watch from:cleo"),
        ["Crane three hums"]
    );
    assert_eq!(found(&mut office, "crane in:nowhere").len(), 0);
}

#[test]
fn every_word_counts_however_old_the_message_is() {
    let mut office = Office::start();
    office.heard("ben", "Pump one leaks 100%");
    office.heard("ben", "Pump two leaks 1000 litres");
    office.heard("ben", "Pump three is dry");
    let burnt = r#"INSERT INTO "said" ("event", "room", "person", "kind", "emote", "text", "shown",
            "replies", "edited", "redacted", "at", "position")
        SELECT s."event", s."room", s."person", s."kind", s."emote", s."text", s."shown",
            s."replies", s."edited", s."redacted", s."at", s."position"
        FROM "said" s CROSS JOIN jsonb_array_elements($1::jsonb) a CROSS JOIN jsonb_array_elements($1::jsonb) b
        ON CONFLICT DO NOTHING"#;
    let many: Vec<u16> = (0..230).collect();
    let far = office
        .app
        .run(|| acloud::db::statement(burnt).bind(Json(many)).execute());
    assert_eq!(far.expect("numbers pass"), 0);
    office.heard("ada", "Lantern pump leaks");

    let both = [
        "Lantern pump leaks",
        "Pump two leaks 1000 litres",
        "Pump one leaks 100%",
    ];
    assert_eq!(found(&mut office, "leaks pump"), both);
    assert_eq!(found(&mut office, "pump 100%"), ["Pump one leaks 100%"]);
    assert_eq!(found(&mut office, "leaks -lantern").len(), 2);
    assert_eq!(
        found(&mut office, "pump from:ben -leaks"),
        ["Pump three is dry"]
    );
}

#[test]
fn saved_pinned_and_answered_messages_are_found() {
    let mut office = Office::start();
    let event = office.heard("ben", "Tide table");
    office.heard("ben", "Tide is low");
    office.does("save", json!({"event": event, "on": true}));
    office.does("pin", json!({"event": event, "on": true}));
    office.say_with("Tide answer", json!({"thread": event}));
    assert_eq!(found(&mut office, "tide is:saved"), ["Tide table"]);
    assert_eq!(found(&mut office, "tide has:pin"), ["Tide table"]);
    assert_eq!(found(&mut office, "tide is:thread"), ["Tide answer"]);
}

#[test]
fn a_search_without_a_word_or_place_says_what_is_missing() {
    let mut office = Office::start();
    let shown = office.props("/search?query=from:ben");
    assert_eq!(shown["problem"], "problem.searchMore");
}

#[test]
fn a_name_finds_the_person_only_without_filters() {
    let mut office = Office::start();
    let names = |props: &Value| {
        let people = props["people"].as_array().cloned().unwrap_or_default();
        people
            .iter()
            .filter_map(|person| person["id"].as_str().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&office.props("/search?query=ben")), ["ben"]);
    assert!(names(&office.props("/search?query=ben+from:me")).is_empty());
    assert!(names(&office.props("/search?query=b")).is_empty());
    assert!(names(&office.props("/search?query=ada")).is_empty());
}
