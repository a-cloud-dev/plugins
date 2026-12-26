use crate::made::{act, again, desk, pages};
use serde_json::json;

#[test]
fn a_form_is_made_filled_and_saved() {
    let mut desk = desk(pages(&["Name"]));
    let add = |area: [i32; 4], kind| json!({ "on": "form", "do": "add", "page": 0, "area": area, "kind": kind });
    let mut name = add([120, 70, 200, 20], json!({ "as": "text" }));
    name["name"] = json!("Name");
    act(&mut desk, name);
    let mut agreed = add([120, 100, 16, 16], json!({ "as": "check" }));
    agreed["name"] = json!("Agreed");
    act(&mut desk, agreed);
    let mut city = add(
        [120, 130, 200, 20],
        json!({ "as": "choice", "options": ["Bern", "Wien"] }),
    );
    city["name"] = json!("City");
    act(&mut desk, city);
    act(
        &mut desk,
        json!({ "on": "form", "do": "write", "name": "Name", "text": "Jürgen Example" }),
    );
    act(
        &mut desk,
        json!({ "on": "form", "do": "tick", "name": "Agreed", "to": true }),
    );
    act(
        &mut desk,
        json!({ "on": "form", "do": "choose", "name": "City", "values": ["Wien"] }),
    );
    let fields = again(&desk).view().unwrap()["fields"].clone();
    assert_eq!(fields[0]["value"], json!(["Jürgen Example"]));
    assert_eq!(fields[1]["places"][0]["chosen"], true);
    assert_eq!(fields[2]["value"], json!(["Wien"]));
    let place = &fields[0]["places"][0]["box"];
    assert!(
        (place[0].as_f64().unwrap() - 120.0).abs() < 0.5
            && (place[1].as_f64().unwrap() - 70.0).abs() < 0.5
    );
}

#[test]
fn a_drawn_signature_stays_on_the_page() {
    let mut desk = desk(pages(&["Sign here"]));
    act(
        &mut desk,
        json!({ "on": "form", "do": "sign", "page": 0, "strokes": [[[100, 300], [130, 280], [160, 310]]], "look": { "color": "#101040", "width": 2 } }),
    );
    act(
        &mut desk,
        json!({ "on": "form", "do": "signTyped", "page": 0, "at": [100, 400], "text": "Ada Example", "height": 30, "look": { "color": "#101040" } }),
    );
    act(
        &mut desk,
        json!({ "on": "form", "do": "stroke", "page": 0, "area": [40, 40, 14, 14], "sign": "check", "look": { "color": "#000000" } }),
    );
    let view = again(&desk).view().unwrap();
    let filled = view["comments"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|note| note["filled"] == true)
        .count();
    assert_eq!(filled, 3);
}
