use crate::made::{stream, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

fn script(event: &str, code: &str) -> String {
    let code = code.replace('(', "\\(").replace(')', "\\)");
    format!("/{event} << /S /JavaScript /JS ({code}) >> ")
}

fn field(name: &str, top: u32, actions: &str) -> String {
    format!(
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T ({name}) /F 4 /P 4 0 R /Rect [120 {} 320 {top}] /DA (/Helv 12 Tf 0 g) /AA << {actions} >> >>",
        top - 20
    )
}

pub fn order() -> Vec<u8> {
    let euro = script("F", "AFNumber_Format(2, 2, 0, 0, \" \\\\u20AC\", false);");
    let sum = |code: &str| euro.clone() + &script("C", code);
    let within = script("V", "AFRange_Validate(true, 1, true, 99);");
    let mut all = vec![
        "<< /Type /Catalog /Pages 2 0 R /AcroForm 6 0 R >>".to_string(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Title (Invented order) >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R /Annots [7 0 R 8 0 R 9 0 R 10 0 R 11 0 R 12 0 R 13 0 R] /Resources << /Font << /Helv 14 0 R >> >> >>".into(),
        stream("BT /Helv 12 Tf 72 760 Td (Bestellung) Tj ET"),
        "<< /Fields [7 0 R 8 0 R 9 0 R 10 0 R 11 0 R 12 0 R 13 0 R] /CO [9 0 R 10 0 R 11 0 R 12 0 R] /DA (/Helv 12 Tf 0 g) /DR << /Font << /Helv 14 0 R >> >> >>".into(),
        field("Menge", 720, &(script("F", "AFNumber_Format(0, 2, 0, 0, \"\", false);") + &within)),
        field("Preis", 690, &euro),
        field("Zeile", 660, &sum("AFSimple_Calculate(\"PRD\", new Array (\"Menge\", \"Preis\"));")),
        field("Steuer", 630, &sum("/** BVCALC Zeile * 0.19 EVCALC **/ event.value = 0;")),
        field("Summe", 600, &sum("AFSimple_Calculate(\"SUM\", new Array (\"Zeile\", \"Steuer\"));")),
        field("Eigen", 570, &script("C", "event.value = this.getField(\"Menge\").value * 3;")),
        field("Tag", 540, &script("F", "AFDate_FormatEx(\"dd.mm.yyyy\");")),
    ];
    all.push(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    );
    written(&all)
}

fn write(desk: &mut Desk, name: &str, text: &str) -> Result<Value, String> {
    let order = json!({ "on": "form", "do": "write", "name": name, "text": text });
    desk.act(&order.to_string(), None)
}

fn named(desk: &Desk, name: &str) -> Value {
    let fields = desk.view().unwrap()["fields"].take();
    let fields = fields.as_array().unwrap();
    fields
        .iter()
        .find(|field| field["name"] == name)
        .unwrap()
        .clone()
}

#[test]
fn sums_are_worked_out_without_a_script_and_read_as_the_form_wants() {
    let mut desk = Desk::open("Order.pdf", order(), None, "Ada").unwrap();
    write(&mut desk, "Menge", "3").unwrap();
    write(&mut desk, "Preis", "1.200,5").unwrap();
    for (name, value, reads) in [
        ("Preis", "1200.5", "1.200,50 €"),
        ("Zeile", "3601.5", "3.601,50 €"),
        ("Steuer", "684.285", "684,29 €"),
        ("Summe", "4285.785", "4.285,79 €"),
    ] {
        let field = named(&desk, name);
        assert_eq!(
            (&field["value"], &field["reads"]),
            (&json!([value]), &json!(reads))
        );
        assert_eq!(
            (&field["rule"]["comma"], &field["script"]),
            (&json!(true), &json!(false))
        );
    }
    write(&mut desk, "Preis", "1200,5").unwrap();
    assert_eq!(named(&desk, "Summe")["value"], json!(["4285.785"]));
}

#[test]
fn what_does_not_fit_is_refused_by_name_and_nothing_changes() {
    let mut desk = Desk::open("Order.pdf", order(), None, "Ada").unwrap();
    write(&mut desk, "Menge", "3").unwrap();
    for (name, text, code) in [
        ("Preis", "abc", "format:"),
        ("Tag", "31.2.2026", "format:"),
        ("Menge", "100", "range:"),
    ] {
        let refused = write(&mut desk, name, text).unwrap_err();
        assert!(refused.starts_with(code), "{refused}");
    }
    assert_eq!(named(&desk, "Menge")["value"], json!(["3"]));
    assert_eq!(named(&desk, "Menge")["rule"]["most"], json!(99.0));
    assert_eq!(named(&desk, "Tag")["rule"]["pattern"], json!("dd.mm.yyyy"));
}

#[test]
fn a_field_with_a_script_of_its_own_is_named_and_stays_empty() {
    let mut desk = Desk::open("Order.pdf", order(), None, "Ada").unwrap();
    write(&mut desk, "Menge", "3").unwrap();
    let own = named(&desk, "Eigen");
    assert_eq!((&own["script"], &own["value"]), (&json!(true), &json!([])));
}
