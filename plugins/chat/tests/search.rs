mod kit;

use acloud::serde_json::{Value, json};
use kit::Office;

fn found(office: &mut Office, query: &str) -> Vec<String> {
    let encoded = query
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
    let watch = office
        .app
        .stand_ins()
        .chat
        .add_room("watch", &["ada", "cleo"]);
    office.heard("ben", "Crane one is broken");
    office.heard("ada", "Crane two works https://example.org");
    office
        .app
        .stand_ins()
        .chat
        .say(&watch, "cleo", "Crane three hums");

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
