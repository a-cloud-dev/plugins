use crate::kit::{Kit, card, is_refused};
use acloud::serde_json::{Value, json};

const MOST: u32 = 1024;

fn signs(from: u32) -> String {
    let signs = (from..from + MOST).filter_map(char::from_u32);
    signs.collect()
}

fn full() -> Value {
    let long = signs(0x4e00);
    let entries = json!([{"label": "home", "value": long}]);
    json!({
        "name": long, "prefix": long, "given": long, "middle": long, "family": long,
        "suffix": long, "phonetic_given": long, "phonetic_family": long, "nickname": long,
        "file_as": long, "company": long, "department": long, "job": long,
        "emails": entries, "phones": entries, "sites": entries, "chats": entries,
        "relations": entries, "custom": entries, "notes": long,
        "labels": [signs(0x5e00).chars().take(100).collect::<String>()],
    })
}

#[test]
fn a_field_holds_1024_signs_of_every_script() {
    let mut kit = Kit::start();
    let id = kit.create(full());
    let twin = kit.create(full());
    let kept = kit.person(id)["fields"].clone();
    for name in ["given", "family", "company", "job", "nickname", "notes"] {
        assert_eq!(kept[name], full()[name], "{name}");
    }
    assert_eq!(kept["emails"][0]["value"], full()["emails"][0]["value"]);
    assert_eq!(kept["labels"], full()["labels"]);
    let words: String = signs(0x4e00).chars().take(20).collect();
    assert_eq!(kit.data("/ids").as_array().map(Vec::len), Some(2));
    assert_eq!(kit.names(&format!("/?q={words}")).len(), 2);
    kit.props("/merge");
    kit.put(&format!("/c/{twin}"), json!({"patch": {"job": "Pilot"}}));
    assert_eq!(kit.person(twin)["fields"]["job"], "Pilot");
    let longer = json!({"fields": {"name": "ß".repeat(2001)}});
    assert!(is_refused(&kit.post("/c", longer)));
}

#[test]
fn a_card_of_a_phone_is_kept_however_long_its_lines_are() {
    let mut kit = Kit::start();
    let long: String = signs(0x4e00) + &signs(0x5e00) + &signs(0x6e00);
    let more = format!("EMAIL:{long}\nTEL:{long}\nCATEGORIES:{long}\nORG:{long}\nBDAY:{long}");
    let written = card("long", &long, &more);
    kit.phone_adds("long", &written);
    let shown = kit.props("/")["found"]["rows"][0].clone();
    assert!(long.starts_with(shown["name"].as_str().unwrap_or("?")));
    let id = shown["id"].as_i64().unwrap_or_default();
    kit.props("/merge");
    kit.put("/star", json!({"ids": [id], "on": true}));
    kit.put(&format!("/c/{id}"), json!({"patch": {"job": "Pilot"}}));
    kit.put("/labels/apply", json!({"ids": [id], "add": ["Choir"]}));
    let shown = kit.props("/")["found"]["rows"][0].clone();
    assert_eq!(
        (&shown["job"], &shown["labels"]),
        (&json!("Pilot"), &json!(["Choir"]))
    );
    let book = kit.book();
    let kept = kit.entries(&book).remove(0).data;
    assert!(kept.replace("\r\n ", "").contains(&format!("ORG:{long}")));
}

#[test]
fn five_hundred_values_of_a_kind_are_kept_and_one_more_is_refused() {
    let mut kit = Kit::start();
    let entries = |count: usize| {
        let all =
            (0..count).map(|n| json!({"label": "home", "value": format!("v{n}@example.com")}));
        Value::Array(all.collect())
    };
    let id = kit.create(json!({"name": "Vera Vielfach", "emails": entries(500)}));
    let kept = kit.person(id)["fields"]["emails"].clone();
    assert_eq!(kept.as_array().map(Vec::len), Some(500));
    let more = json!({"patch": {"emails": entries(501)}});
    assert!(is_refused(&kit.put(&format!("/c/{id}"), more)));
}
