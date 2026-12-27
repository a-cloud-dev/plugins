use crate::made::{act, desk, found, has, stream, unpacked, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

const STRANGE: [&str; 17] = [
    "KeptCatalogKey",
    "KeptPieceInfo",
    "KeptMetadata",
    "KeptPageKey",
    "KeptAnnotation",
    "KeptLayer",
    "KeptStructure",
    "KeptAltText",
    "KeptIntent",
    "KeptThread",
    "KeptDestination",
    "KeptScript",
    "KeptGraphicsState",
    "KeptFormKey",
    "KeptFieldAction",
    "KeptLabel",
    "KeptUnknownStream",
];

fn strange() -> Vec<u8> {
    let page = |content: usize, more: &str| {
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents {content} 0 R /Resources << /Font << /F1 4 0 R >> /ExtGState << /G1 << /Type /ExtGState /ca 0.5 /KeptGraphicsState true >> >> /Properties << /L1 11 0 R >> >> {more} >>"
        )
    };
    let text = |words: &str| {
        stream(&format!(
            "/Artifact BMC 0.9 0.2 0.1 rg 300 300 120 80 re f EMC /G1 gs /OC /L1 BDC BT /F1 14 Tf 72 700 Td ({words}) Tj ET EMC"
        ))
    };
    written(&[
        "<< /Type /Catalog /Pages 2 0 R /KeptCatalogKey 9 0 R /Metadata 10 0 R /OCProperties << /OCGs [11 0 R] /D << /Order [11 0 R] /ON [11 0 R] >> >> /MarkInfo << /Marked true >> /StructTreeRoot 12 0 R /OutputIntents [<< /Type /OutputIntent /S /GTS_PDFA1 /OutputConditionIdentifier (KeptIntent) >>] /Threads [<< /Type /Thread /I << /Title (KeptThread) >> >>] /Names << /Dests << /Names [(KeptDestination) [5 0 R /Fit]] >> /JavaScript << /Names [(KeptScript) << /S /JavaScript /JS (app.alert\\(1\\)) >>] >> >> /PageLabels << /Nums [0 << /S /r /P (KeptLabel) >>] >> /AcroForm << /Fields [14 0 R] /KeptFormKey 7 >> >>".to_string(),
        "<< /Type /Pages /Kids [5 0 R 7 0 R] /Count 2 >>".to_string(),
        "<< /Title (Strange things) /Producer (Invented) >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        page(6, "/StructParents 0 /KeptPageKey (page one) /PieceInfo << /Invented << /LastModified (D:20260101000000Z) /Private (KeptPieceInfo) >> >> /Annots [13 0 R 14 0 R]"),
        text("The first page"),
        page(8, "/KeptPageKey (page two) /Tabs /S"),
        text("The second page"),
        stream("KeptUnknownStream of an invented program"),
        {
            let xml = "<x:xmpmeta xmlns:x='adobe:ns:meta/' KeptMetadata=''/>";
            format!("<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{xml}\nendstream", xml.len())
        },
        "<< /Type /OCG /Name (KeptLayer) >>".to_string(),
        "<< /Type /StructTreeRoot /K [<< /S /KeptStructure /P 12 0 R /Alt (KeptAltText) /Pg 5 0 R /K 0 >>] >>".to_string(),
        "<< /Type /Annot /Subtype /KeptAnnotation /Rect [400 100 450 150] /Contents (invented kind) >>".to_string(),
        "<< /Type /Annot /Subtype /Widget /FT /Tx /T (total) /Rect [72 500 200 520] /AA << /C << /S /JavaScript /JS (KeptFieldAction) >> >> >>".to_string(),
    ])
}

fn missing(saved: &[u8]) -> Vec<&'static str> {
    let all = unpacked(saved);
    STRANGE
        .into_iter()
        .filter(|name| !has(&all, name))
        .collect()
}

fn picture(desk: &mut Desk, page: usize) -> Vec<u8> {
    desk.picture(&json!({ "page": page, "scale": 1.0 }).to_string())
        .unwrap()
}

fn highlighted(desk: &mut Desk) -> Value {
    let boxes = found(desk, 0, "first");
    act(
        desk,
        json!({ "on": "comment", "do": "mark", "kind": "highlight", "parts": [{ "page": 0, "boxes": boxes }] }),
    )
}

#[test]
fn a_comment_leaves_everything_unknown_in_place() {
    let mut desk = desk(strange());
    let before = picture(&mut desk, 1);
    highlighted(&mut desk);
    let saved = desk.save().unwrap();
    let mut again = crate::made::desk(saved.clone());

    assert_eq!(missing(&strange()), Vec::<&str>::new());
    assert_eq!(missing(&saved), Vec::<&str>::new());
    assert!(picture(&mut again, 1) == before, "page two looks different");
}

#[test]
fn turning_and_moving_pages_leaves_the_rest_in_place() {
    let mut desk = desk(strange());
    act(
        &mut desk,
        json!({ "on": "sheet", "do": "turn", "pages": [0], "by": 90 }),
    );
    act(
        &mut desk,
        json!({ "on": "sheet", "do": "move", "pages": [1], "to": 0 }),
    );
    let saved = desk.save().unwrap();

    assert_eq!(missing(&saved), Vec::<&str>::new());
}

#[test]
fn changed_text_leaves_the_rest_in_place() {
    let mut desk = desk(strange());
    let content = crate::made::ask(&mut desk, json!({ "ask": "content", "page": 0 }));
    let block = content["blocks"][0]["block"].clone();
    act(
        &mut desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": block, "text": "The changed page" }),
    );
    let saved = desk.save().unwrap();
    let mut again = crate::made::desk(saved.clone());

    assert_eq!(found(&mut again, 0, "changed").len(), 1);
    assert_eq!(missing(&saved), Vec::<&str>::new());
}

#[test]
fn a_file_saved_without_a_change_looks_the_same() {
    let mut desk = desk(strange());
    let mut again = crate::made::again(&desk);

    for page in 0..2 {
        assert!(picture(&mut desk, page) == picture(&mut again, page));
    }
    assert_eq!(missing(&desk.save().unwrap()), Vec::<&str>::new());
}

pub fn signed() -> Vec<u8> {
    written(&[
        "<< /Type /Catalog /Pages 2 0 R /AcroForm << /SigFlags 3 /Fields [7 0 R] >> >>".to_string(),
        "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".to_string(),
        "<< /Title (Signed) >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 6 0 R /Annots [7 0 R] /Resources << /Font << /F1 4 0 R >> >> >>".to_string(),
        stream("BT /F1 14 Tf 72 700 Td (The first signed page) Tj ET"),
        "<< /Type /Annot /Subtype /Widget /FT /Sig /T (seal) /Rect [72 100 200 140] /P 5 0 R /V 8 0 R >>".to_string(),
        "<< /Type /Sig /Filter /Adobe.PPKLite /SubFilter /adbe.pkcs7.detached /ByteRange [0 100 200 100] /Contents <308201AB> /Name (Ada Example) >>".to_string(),
    ])
}

#[test]
fn a_signed_file_says_so_and_a_comment_only_adds_to_its_bytes() {
    let mut desk = desk(signed());
    let view = desk.view().unwrap();
    let state = view["state"].clone();
    assert_eq!(view["fields"][0]["signed"], true);
    highlighted(&mut desk);
    let saved = desk.save().unwrap();

    assert_eq!(state["signed"], true);
    assert!(
        saved.starts_with(&signed()),
        "the signed bytes were changed"
    );
    assert!(saved.len() > signed().len());
}
