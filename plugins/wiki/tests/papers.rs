use acloud::db::statement;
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

fn portable(pages: &[&str]) -> Vec<u8> {
    let count = pages.len();
    let kids: Vec<String> = (0..count).map(|at| format!("{} 0 R", 4 + at * 2)).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {count} >>",
            kids.join(" ")
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_owned(),
    ];
    for (at, words) in pages.iter().enumerate() {
        let shown = format!("BT /F1 12 Tf 72 700 Td ({words}) Tj ET");
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents {} 0 R /Resources << /Font << /F1 3 0 R >> >> >>",
            5 + at * 2
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{shown}\nendstream",
            shown.len()
        ));
    }
    let mut file = "%PDF-1.4\n".to_owned();
    let mut places = String::new();
    for (at, object) in objects.iter().enumerate() {
        places.push_str(&format!("{:010} 00000 n \n", file.len()));
        file.push_str(&format!("{} 0 obj\n{object}\nendobj\n", at + 1));
    }
    let start = file.len();
    let size = objects.len() + 1;
    file.push_str(&format!("xref\n0 {size}\n0000000000 65535 f \n{places}trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n"));
    file.into_bytes()
}

#[test]
fn words_on_every_page_of_a_pdf_are_found() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Papers", "see below");
    let mut leaves = vec!["The sounding of the fairway"];
    leaves.extend([". . ."; 18]);
    leaves.push("Shallow near the pier");
    let files = [
        ("chart.pdf", portable(&leaves)),
        ("broken.pdf", b"%PDF-1.4 nothing".to_vec()),
    ];
    for (name, bytes) in &files {
        wiki.app.stand_ins().attach(name, "application/pdf", bytes);
        wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    }
    wiki.app.run_jobs().expect("the files are read");
    for words in ["sounding fairway", "shallow pier"] {
        let hits = wiki.props(&format!("/search?q={words}&kind=file"))["hits"].clone();
        assert_eq!(hits[0]["file"], "chart.pdf", "{words}");
    }
    assert!(wiki.ben().found("q=shallow&kind=file").is_empty());
    let old = ["DELETE FROM file_text", "DELETE FROM file_words"];
    let forget = || {
        old.into_iter()
            .try_for_each(|one| statement(one).execute().map(drop))
    };
    wiki.app.run(forget).expect("the words are gone");
    assert!(wiki.ada().found("q=shallow&kind=file").is_empty());
    wiki.app
        .run_job("read_missing_files", "null")
        .expect("the night");
    wiki.app.run_jobs().expect("the files are read again");
    assert_eq!(wiki.found("q=shallow&kind=file"), ["Papers"]);
}
