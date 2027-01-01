use acloud::serde_json::{Value as Json, from_str, from_value, json};
use forms::answer::{Values, filled_in, is_sound, walk, wrong_with};
use forms::paper::Item;

fn cases(text: &str) -> Vec<Json> {
    from_str(text).expect("the cases are JSON")
}

fn item_of(case: &Json) -> Item {
    let mut whole = json!({"id": "q", "low": 1, "high": 5});
    let given = case.as_object().expect("an item").clone();
    whole.as_object_mut().expect("an object").extend(given);
    from_value(whole).expect("an item")
}

#[test]
fn the_server_finds_the_same_faults_as_the_page() {
    for case in cases(include_str!("answers.json")) {
        let value = from_value(case["value"].clone()).expect("a value");
        let wrong = wrong_with(&item_of(&case["item"]), &value);
        assert_eq!(wrong, case["wrong"].as_str(), "{case}");
    }
}

#[test]
fn the_server_goes_the_same_way_as_the_page() {
    for case in cases(include_str!("flow.json")) {
        let listed = case["items"].as_array().expect("items");
        let items: Vec<Item> = listed.iter().map(item_of).collect();
        let values: Values = from_value(case["values"].clone()).expect("values");
        let pages: Vec<Vec<&str>> = walk(&items, &values)
            .iter()
            .map(|page| page.iter().map(|item| item.id.as_str()).collect())
            .collect();
        assert_eq!(json!(pages), case["pages"], "{}", case["name"]);
        if let Some(text) = case["text"].as_str() {
            assert_eq!(filled_in(text, &items, &values), case["filled"]);
        }
    }
}

#[test]
fn an_answer_the_question_never_offered_is_not_sound() {
    let one = json!({"kind": "one", "options": [{"id": "a"}, {"id": "b"}]});
    let grid = json!({"kind": "grid", "rows": [{"id": "r"}], "options": [{"id": "a"}]});
    let cases = [
        (&one, json!({"picks": ["a"]}), true),
        (&one, json!({"picks": ["z"]}), false),
        (&one, json!({"picks": ["a", "b"]}), false),
        (&one, json!({"other": "tea"}), false),
        (&one, json!({"text": "a"}), false),
        (&grid, json!({"lines": {"r": ["a"]}}), true),
        (&grid, json!({"lines": {"x": ["a"]}}), false),
        (&json!({"kind": "stars"}), json!({"number": 6}), false),
        (
            &json!({"kind": "scale", "low": 0}),
            json!({"number": 0}),
            true,
        ),
        (
            &json!({"kind": "date"}),
            json!({"text": "2027-02-30"}),
            false,
        ),
        (&json!({"kind": "time"}), json!({"text": "24:00"}), false),
        (&json!({"kind": "text"}), json!({"text": "hello"}), false),
    ];
    for (item, value, is_fine) in cases {
        let given = from_value(value.clone()).expect("a value");
        assert_eq!(is_sound(&item_of(item), &given), is_fine, "{item} {value}");
    }
}
