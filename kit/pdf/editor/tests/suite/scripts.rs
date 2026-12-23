use crate::made::{act, again, desk, has, stream, written};
use pdf_editor::Desk;
use pdfcraft_engine::js::DocumentScriptEvent;
use pdfcraft_engine::{DocId, Edit, EditError, FieldValue, Session};
use serde_json::{Value, json};
use std::sync::Arc;

const SCRIPTS: [&str; 6] = [
    "this.getField\\('Total'\\).value = 'by opening'; app.alert\\('opened'\\);",
    "function twice\\(n\\) { return 2 * n; } this.getField\\('Total'\\).value = 'by document';",
    "event.rc = false; this.getField\\('Total'\\).value = 'by key';",
    "event.value = 'by format';",
    "event.rc = false; app.alert\\('refused'\\);",
    "event.value = 'by sum';",
];

fn script(at: usize) -> String {
    format!("<< /S /JavaScript /JS ({}) >>", SCRIPTS[at])
}

fn field(name: &str, value: &str, top: u32, actions: &str) -> String {
    format!(
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T ({name}) /V ({value}) /DV ({value}) /F 4 /P 4 0 R /Rect [120 {} 320 {top}] /DA (/Helv 12 Tf 0 g) /AA << {actions} >> >>",
        top - 20
    )
}

fn scripted() -> Vec<u8> {
    written(&[
        format!(
            "<< /Type /Catalog /Pages 2 0 R /AcroForm 6 0 R /OpenAction {} /Names << /JavaScript << /Names [(Sums) {}] >> >> >>",
            script(0),
            script(1)
        ),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Title (Invented order) >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R /Annots [7 0 R 8 0 R] /Resources << /Font << /Helv 9 0 R >> >> >>".into(),
        stream("BT /Helv 12 Tf 72 760 Td (Invented order) Tj ET"),
        "<< /Fields [7 0 R 8 0 R] /CO [8 0 R] /DA (/Helv 12 Tf 0 g) /DR << /Font << /Helv 9 0 R >> >> >>".into(),
        field(
            "Amount",
            "3",
            720,
            &format!("/K {} /F {} /V {}", script(2), script(3), script(4)),
        ),
        field("Total", "7", 680, &format!("/C {}", script(5))),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    ])
}

fn values(desk: &Desk) -> Option<[Value; 2]> {
    let view = desk.view().ok()?;
    let fields = view["fields"].as_array()?;
    let of = |name: &str| {
        let field = fields.iter().find(|field| field["name"] == name)?;
        Some(field["value"].clone())
    };
    Some([of("Amount")?, of("Total")?])
}

fn holding(amount: &str) -> Option<[Value; 2]> {
    Some([json!([amount]), json!(["7"])])
}

fn scripts_known(bytes: &[u8]) -> Option<usize> {
    let mut session = Session::new();
    session.set_javascript(false);
    let id = session
        .open_new("order.pdf", Arc::new(bytes.to_vec()))
        .ok()?;
    let document = session.get(id)?;
    let of = |name: &str| {
        let field = document.form.iter().find(|field| field.name == name)?;
        Some(field.actions.scripts.clone())
    };
    let (amount, total) = (of("Amount")?, of("Total")?);
    let on_fields = [
        amount.keystroke,
        amount.format,
        amount.validate,
        total.calculate,
    ];
    Some(document.document_scripts().len() + on_fields.iter().flatten().count())
}

fn kept(bytes: &[u8]) {
    for script in SCRIPTS {
        assert!(has(bytes, script), "{script}");
    }
    assert_eq!(scripts_known(bytes), Some(5));
}

fn typed(session: &mut Session, id: DocId, text: &str) -> Result<(), EditError> {
    session.apply(
        id,
        Edit::SetFieldValue {
            name: "Amount".into(),
            value: FieldValue::Text(text.into()),
        },
    )
}

#[test]
fn a_file_with_scripts_is_filled_in_and_no_script_runs() {
    let mut desk = desk(scripted());
    assert_eq!(values(&desk), holding("3"));
    act(
        &mut desk,
        json!({ "on": "form", "do": "write", "name": "Amount", "text": "41" }),
    );
    assert_eq!(values(&desk), holding("41"));
    desk.undo().unwrap();
    assert_eq!(values(&desk), holding("3"));
    desk.redo().unwrap();
    let saved = desk.save().unwrap();
    kept(&saved);
    assert!(!has(&saved, "(by "));
    assert_eq!(values(&again(&desk)), holding("41"));
}

#[test]
fn scripts_do_nothing_even_when_the_engine_is_told_to_run_them() {
    let mut session = Session::new();
    session.set_javascript(true);
    let id = session.open_new("order.pdf", Arc::new(scripted())).unwrap();
    let opened = session.run_document_actions(id, DocumentScriptEvent::CatalogOpen);
    assert!(opened.alerts.is_empty() && opened.requests.is_empty());
    typed(&mut session, id, "41").unwrap();
    typed(&mut session, id, "42").unwrap();
    session.undo(id).unwrap();
    let output = session.take_js_output(id);
    assert!(output.alerts.is_empty() && output.requests.is_empty());
    assert!(
        output
            .errors
            .iter()
            .any(|error| error.contains("scripts are never run"))
    );
    let saved = session.save_bytes(id).unwrap();
    kept(&saved);
    assert_eq!(values(&desk(saved.to_vec())), holding("41"));
}
