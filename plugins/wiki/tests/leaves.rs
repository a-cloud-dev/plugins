use crate::kit::Wiki;
use acloud::db::statement;
use acloud::serde_json::json;

const FONT: &str =
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>";

fn stream(entries: &str, content: &str) -> String {
    let length = content.len();
    format!("<< {entries} /Length {length} >>\nstream\n{content}\nendstream")
}

fn file_of(objects: &[String]) -> Vec<u8> {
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

fn portable(pages: &[&str]) -> Vec<u8> {
    let kids: Vec<String> = (0..pages.len())
        .map(|at| format!("{} 0 R", 4 + at * 2))
        .collect();
    let (kids, count) = (kids.join(" "), pages.len());
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {count} >>"),
        FONT.to_owned(),
    ];
    for (at, words) in pages.iter().enumerate() {
        let place = 5 + at * 2;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents {place} 0 R /Resources << /Font << /F1 3 0 R >> >> >>"
        ));
        objects.push(stream(
            "",
            &format!("BT /F1 12 Tf 72 700 Td ({words}) Tj ET"),
        ));
    }
    file_of(&objects)
}

fn one_leaf(content: &str, resources: &str, more: &[String]) -> Vec<u8> {
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Kids [3 0 R] /Count 1 /Resources << {resources} >> >>"),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R >>".to_owned(),
        stream("", content),
    ];
    objects.extend_from_slice(more);
    file_of(&objects)
}

fn text_of(bytes: &[u8]) -> String {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let page = wiki.page(space, None, "Papers", "see below");
    wiki.app
        .stand_ins()
        .attach("leaf.pdf", "application/pdf", bytes);
    wiki.post(&format!("/pages/{page}/attachments"), json!({}));
    wiki.app.run_jobs().expect("the file is read");
    let held = wiki
        .app
        .run(|| statement("SELECT body FROM file_text").rows::<(String,)>())
        .expect("the text");
    let words = held[0].0.split_whitespace();
    words.collect::<Vec<_>>().join(" ")
}

#[test]
fn words_stay_whole_however_a_pdf_places_them() {
    let content = "BT /F1 10 Tf 1 0 0 1 50 700 Tm [(Moor) 20 (ing) -300 (line)] TJ
        1 0 0 1 50 680 Tm [(S) -250 (p) -250 (r) -250 (e) -250 (a) -250 (d)] TJ
        0 1 -1 0 300 300 Tm (Turned) Tj 0 -14 Td (upwards) Tj
        1 0 0 1 50 660 Tm 14 TL (first) Tj T* (second) Tj (third) ' ET
        q BI /W 2 /H 2 /BPC 8 /CS /G ID \u{1}(\u{2}\u{3} EI Q
        BT 50 600 Td (after \\(a\\) picture gr\\374n) Tj ET";
    let bytes = one_leaf(content, "/Font << /F1 5 0 R >>", &[FONT.to_owned()]);
    assert_eq!(
        text_of(&bytes),
        "Mooring line Spread Turned upwards first second third after (a) picture grün"
    );
}

#[test]
fn a_pdf_tells_what_the_codes_of_its_fonts_mean() {
    let own = "%!PS-AdobeFont-1.0: Own\n/Encoding 256 array 0 1 255 {1 index exch /.notdef put} for\ndup 1 /H put\ndup 2 /adieresis put\ndup 3 /f_i put\ndup 4 /uni00DF put\nreadonly def\ncurrentfile eexec";
    let codes = "1 begincodespacerange <0000> <ffff> endcodespacerange\n1 beginbfchar <0007> <00d6006c> endbfchar\n2 beginbfrange <0010> <0012> <0041> <0020> <0021> [<03b1> <d83ddea2>] endbfrange";
    let more = [
        "<< /Type /Font /Subtype /Type1 /BaseFont /Own /FontDescriptor 6 0 R >>".to_owned(),
        "<< /Type /FontDescriptor /FontFile 7 0 R >>".to_owned(),
        stream("", own),
        "<< /Type /Font /Subtype /Type0 /Encoding /Identity-H /ToUnicode 9 0 R /DescendantFonts [<< /Type /Font /DW 500 /W [16 [700 700]] >>] >>".to_owned(),
        stream("", codes),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding << /Differences [65 /Euro /eacute] >> >>".to_owned(),
    ];
    let content = "BT /A 12 Tf 50 700 Td <01020304> Tj /B 12 Tf 0 -20 Td <0007001000110012> Tj 0 -20 Td <00200021> Tj /C 12 Tf 0 -20 Td (ABC) Tj ET";
    let fonts = "/Font << /A 5 0 R /B 8 0 R /C 10 0 R >>";
    assert_eq!(
        text_of(&one_leaf(content, fonts, &more)),
        "Häfiß ÖlABC α🚢 €éC"
    );
}

#[test]
fn forms_inside_a_pdf_are_read_and_a_circle_of_them_ends() {
    let more = [
        FONT.to_owned(),
        stream(
            "/Type /XObject /Subtype /Form /Resources << /Font << /F1 5 0 R >> /XObject << /X 6 0 R >> >>",
            "BT /F1 12 Tf (Stamp) Tj ET /X Do",
        ),
    ];
    let resources = "/Font << /F1 5 0 R >> /XObject << /X 6 0 R >>";
    let read = text_of(&one_leaf(
        "/X Do BT /F1 12 Tf 50 50 Td (Berth) Tj ET",
        resources,
        &more,
    ));
    assert!(
        read.starts_with("Stamp") && read.ends_with("Berth"),
        "{read}"
    );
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
