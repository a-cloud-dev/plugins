use crate::made::{act, again, desk, pages};
use pdf_editor::Desk;
use serde_json::{Value, json};

fn change(desk: &mut Desk, name: &str, traits: Value) -> Result<Value, String> {
    let order = json!({ "on": "form", "do": "change", "name": name, "traits": traits });
    desk.act(&order.to_string(), None)
}

fn write(desk: &mut Desk, name: &str, text: &str) {
    let order = json!({ "on": "form", "do": "write", "name": name, "text": text });
    act(desk, order);
}

fn named(desk: &Desk, name: &str) -> Value {
    let fields = desk.view().unwrap()["fields"].take();
    let mut fields = fields.as_array().unwrap().iter();
    fields.find(|field| field["name"] == name).unwrap().clone()
}

fn invoice() -> Desk {
    let mut desk = desk(pages(&["Invoice"]));
    for (at, name) in ["Menge", "Preis", "Zeile", "Mit Steuer"].iter().enumerate() {
        let area = [72.0, 100.0 + 40.0 * at as f64, 160.0, 22.0];
        let order = json!({ "on": "form", "do": "add", "page": 0, "area": area, "kind": { "as": "text" }, "name": name });
        act(&mut desk, order);
    }
    let euro = json!({ "as": "number", "decimals": 2, "comma": true, "unit": "€" });
    let count = json!({ "as": "number", "decimals": 0, "comma": true, "unit": "" });
    change(
        &mut desk,
        "Menge",
        json!({ "wants": count, "limits": [1, 99] }),
    )
    .unwrap();
    change(&mut desk, "Preis", json!({ "wants": euro })).unwrap();
    let row = json!({ "by": "fields", "way": "product", "of": ["Menge", "Preis"] });
    change(&mut desk, "Zeile", json!({ "wants": euro, "works": row })).unwrap();
    let whole = json!({ "by": "formula", "text": "Zeile * 1.19" });
    change(
        &mut desk,
        "Mit Steuer",
        json!({ "wants": euro, "works": whole }),
    )
    .unwrap();
    desk
}

#[test]
fn a_form_made_here_works_out_its_sums_and_keeps_them_in_the_file() {
    let mut desk = again(&invoice());
    write(&mut desk, "Menge", "3");
    write(&mut desk, "Preis", "1.200,5");
    assert_eq!(named(&desk, "Zeile")["reads"], "3.601,50 €");
    assert_eq!(named(&desk, "Mit Steuer")["reads"], "4.285,79 €");
    assert_eq!(named(&desk, "Mit Steuer")["script"], false);
    let over = json!({ "on": "form", "do": "write", "name": "Menge", "text": "100" });
    assert!(
        desk.act(&over.to_string(), None)
            .unwrap_err()
            .starts_with("range:")
    );
}

#[test]
fn what_a_field_wants_is_told_as_it_was_set() {
    let mut desk = invoice();
    let price = named(&desk, "Preis")["rule"].clone();
    assert_eq!(
        (
            &price["kind"],
            &price["decimals"],
            &price["unit"],
            &price["comma"]
        ),
        (&json!("number"), &json!(2), &json!("€"), &json!(true))
    );
    let row = json!({ "by": "fields", "way": "product", "of": ["Menge", "Preis"] });
    assert_eq!(named(&desk, "Zeile")["works"], row);
    assert_eq!(
        named(&desk, "Mit Steuer")["works"],
        json!({ "by": "formula", "text": "Zeile * 1.19" })
    );
    let free =
        json!({ "wants": { "as": "anything" }, "limits": [null, null], "works": { "by": "hand" } });
    change(&mut desk, "Zeile", free).unwrap();
    let field = named(&desk, "Zeile");
    assert_eq!(
        (&field["rule"], &field["works"]),
        (&Value::Null, &Value::Null)
    );
    let date = json!({ "wants": { "as": "date", "pattern": "dd.mm.yyyy" } });
    change(&mut desk, "Menge", date).unwrap();
    assert_eq!(named(&desk, "Menge")["rule"]["pattern"], "dd.mm.yyyy");
}

#[test]
fn a_formula_that_cannot_work_is_refused_with_the_name_it_does_not_know() {
    let mut desk = invoice();
    for (text, told) in [
        ("Zeile * Rabatt", "formula: Rabatt"),
        ("Zeile * ", "formula: "),
        ("Mit\\ Steuer + 1", "formula: Mit Steuer"),
        ("", "formula: "),
    ] {
        let works = json!({ "works": { "by": "formula", "text": text } });
        assert_eq!(
            change(&mut desk, "Mit Steuer", works).unwrap_err(),
            told,
            "{text}"
        );
    }
    let good = json!({ "works": { "by": "formula", "text": "(Zeile + Menge) / (Preis - Menge)" } });
    change(&mut desk, "Mit Steuer", good).unwrap();
}
