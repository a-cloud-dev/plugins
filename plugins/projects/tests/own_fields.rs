use crate::common::*;
use acloud::serde_json::{Value, json};

fn field(w: &mut World, key: &str, name: &str, kind: &str, options: Value) -> i64 {
    let add = json!({"action": "addField", "name": name, "kind": kind, "options": options});
    w.send(&format!("/{key}/config"), add);
    w.named(key, "fields", name)
}

fn put(w: &mut World, issue: i64, field: i64, value: Value) -> u16 {
    let values = json!({"values": {field.to_string(): value}});
    w.app.patch(&format!("/issue/{issue}"), &values).status
}

fn held(w: &mut World, issue: i64, field: i64) -> Value {
    w.read(&format!("/issue/{issue}"))["values"][field.to_string()].clone()
}

#[test]
fn a_field_can_hold_a_moment_several_people_an_address_or_a_paragraph() {
    let mut w = World::new();
    w.project("KIN");
    w.member("KIN", BEN, "member");
    let id = w.issue("KIN", "Rope");
    let start = field(&mut w, "KIN", "Tide", "moment", json!([]));
    let crew = field(&mut w, "KIN", "Crew", "people", json!([]));
    let page = field(&mut w, "KIN", "Page", "url", json!([]));
    let notes = field(&mut w, "KIN", "Notes", "paragraph", json!([]));
    for (field, wrong, right) in [
        (
            start,
            json!("2027-01-02 9 o'clock"),
            json!("2027-01-02T09:30"),
        ),
        (crew, json!("ben"), json!(["anna", "ben"])),
        (
            page,
            json!("javascript:alert(1)"),
            json!("https://harbour.example/a"),
        ),
        (notes, json!(7), json!("x".repeat(5000))),
    ] {
        assert_eq!(put(&mut w, id, field, wrong), 422);
        assert!(put(&mut w, id, field, right.clone()) < 300);
        assert_eq!(held(&mut w, id, field), right);
    }
    for query in [
        "Crew = ben",
        "Tide = 2027-01-02",
        "Tide >= \"2027-01-02 09:30\"",
        "Tide < 2027-01-03",
        "Page ~ harbour",
    ] {
        assert_eq!(w.found(query), ["KIN-1"], "{query}");
    }
    for query in [
        "Tide > 2027-01-02",
        "Tide < \"2027-01-02 09:30\"",
        "Crew = mia",
    ] {
        assert!(w.found(query).is_empty(), "{query}");
    }
}

#[test]
fn the_history_names_the_field_and_its_values() {
    let mut w = World::new();
    w.project("HIS");
    let id = w.issue("HIS", "Rope");
    let crew = field(&mut w, "HIS", "Crew", "people", json!([]));
    put(&mut w, id, crew, json!(["anna"]));
    put(&mut w, id, crew, json!(["anna"]));
    put(&mut w, id, crew, json!(["anna", "ben"]));
    let shown = w.read(&format!("/issue/{id}"));
    let told: Vec<_> = shown["activity"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["field"] == "own:Crew")
        .map(|one| (one["oldValue"].clone(), one["newValue"].clone()))
        .collect();
    assert_eq!(
        told,
        [
            (json!("Anna"), json!("Anna, Ben")),
            (Value::Null, json!("Anna"))
        ]
    );
}

#[test]
fn a_choice_takes_only_its_options_and_these_can_be_renamed_and_removed() {
    let mut w = World::new();
    w.project("OPT");
    let id = w.issue("OPT", "Rope");
    let other = w.issue("OPT", "Mast");
    let tide = field(
        &mut w,
        "OPT",
        "Tide",
        "select",
        json!(["High", "Low", "None"]),
    );
    let berth = field(
        &mut w,
        "OPT",
        "Berth",
        "multiselect",
        json!(["A", "B", "C"]),
    );
    assert_eq!(put(&mut w, id, tide, json!("Middle")), 422);
    put(&mut w, id, tide, json!("High"));
    put(&mut w, other, tide, json!("None"));
    put(&mut w, id, berth, json!(["A", "B", "C"]));
    put(&mut w, other, berth, json!(["C"]));
    let set =
        json!({"kind": "value", "argument": json!({"field": tide, "value": "High"}).to_string()});
    w.send(
        "/OPT/rules",
        json!({"name": "Tide", "event": "created", "steps": [{"actions": [set]}]}),
    );
    let edit = json!({"action": "editField", "id": tide, "name": "Water", "options": [
        {"name": "Low", "was": "High"}, {"name": "High", "was": "Low"}, {"name": "Slack"}]});
    w.send("/OPT/config", edit);
    let edit = json!({"action": "editField", "id": berth, "name": "Berth", "options": [
        {"name": "B", "was": "B"}, {"name": "Quay", "was": "A"}]});
    w.send("/OPT/config", edit);
    assert_eq!(held(&mut w, id, tide), "Low");
    assert_eq!(held(&mut w, other, tide), Value::Null);
    assert_eq!(held(&mut w, id, berth), json!(["Quay", "B"]));
    assert_eq!(held(&mut w, other, berth), Value::Null);
    let shown = w.config("OPT");
    assert_eq!(shown["fields"][0]["name"], "Water");
    assert_eq!(
        shown["fields"][0]["options"],
        json!(["Low", "High", "Slack"])
    );
    let third = w.issue("OPT", "Sail");
    w.app.run_jobs().unwrap();
    assert_eq!(held(&mut w, third, tide), "Low");
    let none = json!({"action": "editField", "id": tide, "name": "Water", "options": []});
    assert_eq!(w.app.post("/OPT/config", &none).status, 422);
}

#[test]
fn a_project_with_the_same_settings_follows_a_renamed_option() {
    let mut w = World::new();
    w.project("ONE");
    w.project("TWO");
    let tide = field(&mut w, "ONE", "Tide", "select", json!(["High", "Low"]));
    w.send("/TWO/config", json!({"action": "follow", "project": "ONE"}));
    let theirs = w.named("TWO", "fields", "Tide");
    let id = w.issue("TWO", "Rope");
    put(&mut w, id, theirs, json!("High"));
    let edit = json!({"action": "editField", "id": tide, "name": "Tide", "options": [
        {"name": "Flood", "was": "High"}, {"name": "Low", "was": "Low"}]});
    w.send("/ONE/config", edit);
    assert_eq!(held(&mut w, id, theirs), "Flood");
    let config = w.config("TWO");
    assert_eq!(config["fields"][0]["options"], json!(["Flood", "Low"]));
}

#[test]
fn a_second_choice_depends_on_the_first() {
    let mut w = World::new();
    w.project("DEP");
    let [whole, pump, keel, bare] = ["Whole", "Pump", "Keel", "Bare"].map(|n| w.issue("DEP", n));
    let given = json!(["Hull -> Keel", "Engine", "Engine → Pump", "Engine room"]);
    let part = field(&mut w, "DEP", "Part", "cascade", given);
    let options = json!([
        "Hull",
        "Hull → Keel",
        "Engine",
        "Engine → Pump",
        "Engine room"
    ]);
    assert_eq!(w.config("DEP")["fields"][0]["options"], options);
    assert_eq!(put(&mut w, whole, part, json!("Hull → Pump")), 422);
    put(&mut w, whole, part, json!("Engine"));
    put(&mut w, pump, part, json!("Engine → Pump"));
    put(&mut w, keel, part, json!("Hull → Keel"));
    put(&mut w, bare, part, json!("Engine room"));
    for (query, wanted) in [
        ("Part = engine", vec!["DEP-1", "DEP-2"]),
        ("Part = \"Engine -> Pump\"", vec!["DEP-2"]),
        ("Part in cascadeOption(Engine)", vec!["DEP-1", "DEP-2"]),
        ("Part in cascadeOption(Engine, Pump)", vec!["DEP-2"]),
        ("Part in cascadeOption(Engine, none)", vec!["DEP-1"]),
        ("Part != Engine", vec!["DEP-3", "DEP-4"]),
    ] {
        let mut found = w.found(query);
        found.sort();
        assert_eq!(found, wanted, "{query}");
    }
    let edit = json!({"action": "editField", "id": part, "name": "Part", "options": [
        {"name": "Motor", "was": "Engine"}, {"name": "Motor → Pump", "was": "Engine → Pump"},
        {"name": "Hull", "was": "Hull"}]});
    w.send("/DEP/config", edit);
    assert_eq!(held(&mut w, whole, part), "Motor");
    assert_eq!(held(&mut w, pump, part), "Motor → Pump");
    assert_eq!(held(&mut w, keel, part), Value::Null);
}

#[test]
fn an_import_brings_a_dependent_choice_as_jira_writes_it() {
    let mut w = World::new();
    w.project("CAS");
    let given = json!(["Engine -> Pump", "Hull"]);
    field(&mut w, "CAS", "Part", "cascade", given);
    let file = "Summary,Custom field (Part)\nRope,Engine -> Pump\nMast,Hull\n";
    let imported = w.send("/CAS/import", json!({"csv": file, "statuses": false}));
    assert_eq!(imported["created"], 2, "{imported}");
    assert_eq!(w.found("Part = \"Engine -> Pump\""), ["CAS-1"]);
    assert_eq!(w.found("Part = Hull"), ["CAS-2"]);
}

#[test]
fn a_found_issue_tells_its_own_fields_and_is_sorted_by_them() {
    let mut w = World::new();
    w.project("COL");
    w.member("COL", BEN, "member");
    let [rope, mast] = ["Rope", "Mast"].map(|name| w.issue("COL", name));
    let cost = field(&mut w, "COL", "Unit cost", "number", json!([]));
    let crew = field(&mut w, "COL", "Crew", "people", json!([]));
    let notes = field(&mut w, "COL", "Notes", "paragraph", json!([]));
    put(&mut w, rope, cost, json!(12.5));
    put(&mut w, mast, cost, json!(3));
    put(&mut w, rope, crew, json!(["ben"]));
    put(&mut w, rope, notes, json!("x".repeat(5000)));
    assert_eq!(
        w.found("project = COL ORDER BY \"Unit cost\" DESC"),
        ["COL-1", "COL-2"]
    );
    assert_eq!(
        w.found("project = COL ORDER BY \"Unit cost\" ASC"),
        ["COL-2", "COL-1"]
    );
    let page = w.read("/search?q=key%20%3D%20COL-1");
    let more = &page["issues"][0]["more"];
    assert_eq!(more["reporter"], "Anna");
    let own = more["own"].as_array().unwrap();
    assert_eq!(
        own[0],
        json!({"name": "Unit cost", "kind": "number", "value": 12.5})
    );
    assert_eq!(own[1]["value"], json!(["Ben"]));
    assert_eq!(own[2]["value"].as_str().unwrap().chars().count(), 201);
}

#[test]
fn a_card_of_a_board_shows_up_to_three_own_fields_and_follows_a_new_name() {
    let mut w = World::new();
    w.project("CRD");
    let id = w.issue("CRD", "Rope");
    for name in ["Cost", "Berth", "Tide", "Wind"] {
        let field = field(&mut w, "CRD", name, "text", json!([]));
        put(&mut w, id, field, json!(name.to_lowercase()));
    }
    let set = |fields: Value| json!({"name": "Main", "kind": "kanban", "query": "", "settings": {"cardFields": fields}});
    let shown = w.read("/CRD/board");
    assert_eq!(shown["issues"][0]["more"], Value::Null);
    let path = format!("/CRD/boards/{}", shown["setup"]["id"]);
    let many = set(json!(["own:Cost", "own:Berth", "own:Tide", "own:Wind"]));
    assert_eq!(w.app.put(&path, &many).status, 422);
    let two = set(json!(["points", "own:Cost", "own:Tide"]));
    assert!(w.app.put(&path, &two).status < 300);
    let shown = w.read("/CRD/board");
    let more = &shown["issues"][0]["more"];
    let names: Vec<_> = more["own"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["value"])
        .collect();
    assert_eq!(names, ["cost", "tide"]);
    assert_eq!(more["reporter"], Value::Null);
    let tide = w.named("CRD", "fields", "Tide");
    let edit = json!({"action": "editField", "id": tide, "name": "Water", "options": []});
    w.send("/CRD/config", edit);
    let shown = w.read("/CRD/board");
    assert_eq!(
        shown["setup"]["settings"]["cardFields"],
        json!(["points", "own:Cost", "own:Water"])
    );
    assert_eq!(shown["issues"][0]["more"]["own"][1]["value"], "tide");
}

#[test]
fn a_number_tells_its_unit() {
    let mut w = World::new();
    w.project("UNI");
    let id = w.issue("UNI", "Anchor");
    let weight = field(&mut w, "UNI", "Weight", "number", json!([" kg ", "t"]));
    put(&mut w, id, weight, json!(12.5));
    let found = "/search?q=key%20%3D%20UNI-1";
    let shown = w.read(found);
    let cell = &shown["issues"][0]["more"]["own"][0];
    assert_eq!(
        (&cell["value"], &cell["unit"]),
        (&json!(12.5), &json!("kg"))
    );
    let edit = |unit: &str| json!({"action": "editField", "id": weight, "name": "Weight", "options": [{"name": unit}]});
    w.send("/UNI/config", edit("t"));
    let unit = |w: &mut World| w.read(found)["issues"][0]["more"]["own"][0]["unit"].clone();
    assert_eq!(unit(&mut w), "t");
    w.send("/UNI/config", edit(""));
    assert_eq!(unit(&mut w), Value::Null);
    let long = edit("kilograms and more");
    assert_eq!(w.app.post("/UNI/config", &long).status, 422);
    let fits = edit("kilograms");
    assert!(w.app.post("/UNI/config", &fits).status < 300);
}
