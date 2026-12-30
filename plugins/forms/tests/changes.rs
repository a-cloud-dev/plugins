use acloud::serde_json::{Value, from_str, json};

use crate::kit::Forms;

fn item(text: &Value) -> Value {
    let (id, title) = text
        .as_str()
        .and_then(|text| text.split_once(':'))
        .expect("id:title");
    json!({"id": id, "kind": "short", "title": title})
}

fn list(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

#[test]
fn a_change_does_the_same_here_as_on_the_page() {
    let cases: Vec<Value> = from_str(include_str!("changes.json")).expect("cases");
    let mut forms = Forms::start();
    for case in cases {
        let before: Vec<Value> = list(&case["before"]).iter().map(item).collect();
        let form = forms.form_of(json!(before));
        let put: Vec<Value> = list(&case["put"]).iter().map(item).collect();
        let change = json!({"put": put, "gone": list(&case["gone"]), "order": case["order"]});
        forms.write(form, change);
        let shown = forms.props(&format!("/forms/{form}"));
        let after: Vec<String> = list(&shown["sheets"]["items"])
            .iter()
            .map(|item| {
                format!(
                    "{}:{}",
                    item["id"].as_str().unwrap_or(""),
                    item["title"].as_str().unwrap_or("")
                )
            })
            .collect();
        assert_eq!(json!(after), case["after"], "{}", case["name"]);
    }
}
