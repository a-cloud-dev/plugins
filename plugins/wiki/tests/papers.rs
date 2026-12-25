use acloud::serde_json::json;

use crate::kit::Wiki;

#[test]
fn words_inside_files_are_found_by_those_who_may_see_the_page() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Papers", "see below");
    let body = "<w:document><w:body><w:p><w:r><w:t>The bollard near the lock is cracked</w:t></w:r></w:p></w:body></w:document>";
    let word = crate::archives::zipped(&[("word/document.xml", body.as_bytes())]);
    let files: [(&str, &[u8]); 3] = [
        ("report.docx", &word),
        ("prices.csv", b"rope;12\nfender;80"),
        ("broken.docx", b"no archive"),
    ];
    for (name, bytes) in files {
        wiki.app
            .stand_ins()
            .attach(name, "application/octet-stream", bytes);
        wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    }
    wiki.app.run_jobs().expect("the files are read");
    let hits = wiki.props("/search?q=crack lock")["hits"].clone();
    assert_eq!(hits[0]["file"], "report.docx");
    assert_eq!(hits[0]["title"], "Papers");
    assert!(
        hits[0]["excerpt"]
            .as_str()
            .is_some_and(|text| text.contains("cracked"))
    );
    assert_eq!(wiki.found("q=fender&kind=file"), ["Papers"]);
    assert_eq!(wiki.found("q=report cracked&kind=file"), ["Papers"]);
    assert_eq!(wiki.found("kind=file").len(), 3);
    assert!(wiki.found("q=crack&titles=yes").is_empty());
    assert!(wiki.ben().found("q=crack").is_empty());
    let shown = wiki.ada().props(&format!("/pages/{page}"));
    let id = shown["attachments"][0]["id"].clone();
    wiki.delete(&format!("/attachments/{id}"));
    assert!(wiki.found("q=crack").is_empty());
}

#[test]
fn words_in_workbooks_slides_and_open_documents_are_found() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Papers", "see below");
    let shared = "<sst><si><r><t>Mooring </t></r><r><t>rope</t></r><rPh><t>aid</t></rPh></si><si><t>Quay wall</t></si></sst>";
    let sheet = r#"<worksheet><sheetData><row><c t="s"><v>1</v></c><c><v>4711</v></c></row><row><c t="s"><v>0</v></c><c t="inlineStr"><is><t>tarred</t></is></c></row></sheetData></worksheet>"#;
    let names = r#"<workbook><sheets><sheet name="Winter stock"/></sheets></workbook>"#;
    let slide =
        "<p:sld><a:p><a:r><a:t>Dredging</a:t></a:r><a:r><a:t> plan</a:t></a:r></a:p></p:sld>";
    let notes = "<p:notes><a:p><a:r><a:t>Mention the sandbank</a:t></a:r></a:p></p:notes>";
    let open = "<office:document-content><text:p>Ferry<text:s/>timetable</text:p></office:document-content>";
    let packed = |parts: &[(&str, &str)]| {
        let parts: Vec<(&str, &[u8])> = parts
            .iter()
            .map(|(name, text)| (*name, text.as_bytes()))
            .collect();
        crate::archives::zipped(&parts)
    };
    let files = [
        (
            "stock.xlsx",
            packed(&[
                ("xl/sharedStrings.xml", shared),
                ("xl/worksheets/sheet1.xml", sheet),
                ("xl/workbook.xml", names),
            ]),
        ),
        (
            "Talk.PPTX",
            packed(&[
                ("ppt/slides/slide1.xml", slide),
                ("ppt/notesSlides/notesSlide1.xml", notes),
            ]),
        ),
        ("ferry.odt", packed(&[("content.xml", open)])),
        ("broken.xlsx", b"no archive".to_vec()),
    ];
    for (name, bytes) in &files {
        wiki.app
            .stand_ins()
            .attach(name, "application/octet-stream", bytes);
        wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    }
    wiki.app.run_jobs().expect("the files are read");
    for (words, file) in [
        ("mooring rope tarred", "stock.xlsx"),
        ("quay 4711", "stock.xlsx"),
        ("winter stock", "stock.xlsx"),
        ("dredging plan", "Talk.PPTX"),
        ("sandbank", "Talk.PPTX"),
        ("ferry timetable", "ferry.odt"),
    ] {
        let hits = wiki.props(&format!("/search?q={words}&kind=file"))["hits"].clone();
        assert_eq!(hits[0]["file"], file, "{words}");
    }
    assert!(wiki.found("q=aid&kind=file").is_empty());
}
