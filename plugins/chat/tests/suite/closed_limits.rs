use acloud::serde_json::{Value, json};

use crate::closed::{DEVICE, asks, locks, news, permitted, sealed};
use crate::kit::Office;

const ADA: &str = "@ada:cloud.example.com";
const BEN: &str = "@ben:cloud.example.com";
const BENS: &str = "PAGEBBBBBBBB";
const CLEOS: &str = "PAGECCCCCCCC";
const KIND: &str = "signed_curve25519";

fn three() -> Office {
    let mut office = permitted();
    sealed(&mut office, "ben");
    office.post("/talk", json!({"people": ["ben", "cleo"], "key": "open"}));
    locks(&mut office, "ada", DEVICE);
    locks(&mut office, "cleo", CLEOS);
    locks(&mut office, "ben", BENS);
    let keys: Value = (0..30)
        .map(|one| (format!("{KIND}:K{one}"), json!({"key": one})))
        .collect::<acloud::serde_json::Map<_, _>>()
        .into();
    let spare = json!({format!("{KIND}:F"): {"key": "f", "fallback": true}});
    let brought = json!({"one_time_keys": keys, "fallback_keys": spare});
    asks(&mut office, BENS, "POST keys/upload", &brought);
    office
}

fn claims(office: &mut Office, device: &str) -> Value {
    let ask = json!({"one_time_keys": {BEN: {BENS: KIND}}});
    asks(office, device, "POST keys/claim", &ask)["body"]["one_time_keys"][BEN][BENS].clone()
}

#[test]
fn keys_are_only_for_people_of_a_common_encrypted_chat() {
    let mut office = three();
    let query = json!({"device_keys": {BEN: []}});
    office.be("cleo");
    let found = asks(&mut office, CLEOS, "POST keys/query", &query);
    assert_eq!(found["body"]["device_keys"][BEN], json!({}));
    assert_eq!(claims(&mut office, CLEOS), Value::Null);
    let post = json!({"messages": {BEN: {BENS: {"word": "stranger"}}}});
    asks(&mut office, CLEOS, "PUT sendToDevice/m.dummy/one", &post);

    office.be("ada");
    let found = asks(&mut office, DEVICE, "POST keys/query", &query);
    assert!(found["body"]["device_keys"][BEN][BENS].is_object());
    assert!(claims(&mut office, DEVICE).is_object());
    office.be("ben");
    let heard = news(&mut office, BENS, &json!({}));
    assert_eq!(heard["toDevice"], json!([]));
}

#[test]
fn nobody_uses_up_the_keys_of_somebody_else() {
    let mut office = three();
    office.be("ada");
    let given: Vec<Value> = (0..25).map(|_| claims(&mut office, DEVICE)).collect();
    let fresh = given
        .iter()
        .filter(|one| one[format!("{KIND}:F")].is_null());
    assert_eq!(fresh.count(), 20);
    assert!(given[24][format!("{KIND}:F")].is_object());
    office.be("ben");
    let counts = news(&mut office, BENS, &json!({}))["counts"].clone();
    assert_eq!(counts[KIND], 10);
}

#[test]
fn nobody_fills_the_box_of_somebody_else() {
    let mut office = three();
    office.be("ada");
    let large = json!({"messages": {BEN: {BENS: {"word": "x".repeat(70_000)}}}});
    let refused = asks(
        &mut office,
        DEVICE,
        "PUT sendToDevice/m.dummy/large",
        &large,
    );
    assert_eq!(refused["status"], 413);
    for number in 0..203 {
        let post = json!({"messages": {BEN: {BENS: {"number": number}}}});
        let line = format!("PUT sendToDevice/m.dummy/{number}");
        assert_eq!(asks(&mut office, DEVICE, &line, &post)["status"], 200);
    }
    office.be("ben");
    let mut heard = Vec::new();
    let mut taken = json!(0);
    loop {
        let step = news(&mut office, BENS, &json!({"taken": taken}));
        let letters = step["toDevice"].as_array().expect("letters").clone();
        if letters.is_empty() {
            break;
        }
        taken = step["taken"].clone();
        heard.extend(letters);
    }
    assert_eq!(heard.len(), 200);
    assert_eq!(heard[0]["content"]["number"], 3, "the oldest go first");
    assert_eq!(heard[199]["sender"], ADA);
}
