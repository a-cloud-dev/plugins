use crate::archives::{unzipped, zipped};
use crate::kit::{Wiki, is_refused, stored};
use acloud::pages::Answer;
use acloud::serde_json::{Value, json, to_string};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x01\x2c\0\0\0\x78";
const STYLES: &str = r#"<w:styles><w:style w:styleId="T"><w:name w:val="Title"/></w:style>
<w:style w:styleId="berschrift1"><w:name w:val="heading 1"/></w:style>
<w:style w:styleId="Own"><w:name w:val="Chapter"/><w:basedOn w:val="berschrift1"/></w:style>
<w:style w:styleId="V1"><w:name w:val="toc 1"/></w:style>
<w:style w:styleId="C"><w:name w:val="Source Code"/></w:style></w:styles>"#;
const NUMBERING: &str = r#"<w:numbering><w:abstractNum w:abstractNumId="7">
<w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl><w:lvl w:ilvl="1"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum>
<w:num w:numId="3"><w:abstractNumId w:val="7"/></w:num></w:numbering>"#;
const LINKS: &str = r#"<Relationships><Relationship Id="r1" Target="media/image1.png"/>
<Relationship Id="r2" Target="https://example.com/?a=1&amp;b=2" TargetMode="External"/>
<Relationship Id="r3" Target="media/drawing.emf"/></Relationships>"#;
const NOTES: &str = r#"<w:footnotes><w:footnote w:id="2"><w:p><w:r><w:t>Only in winter</w:t></w:r></w:p></w:footnote></w:footnotes>"#;

fn line(shape: &str, inside: &str) -> String {
    format!("<w:p><w:pPr>{shape}</w:pPr>{inside}</w:p>")
}

fn run(look: &str, text: &str) -> String {
    format!("<w:r><w:rPr>{look}</w:rPr><w:t>{text}</w:t></w:r>")
}

fn styled(style: &str, text: &str) -> String {
    line(&format!(r#"<w:pStyle w:val="{style}"/>"#), &run("", text))
}

fn item(level: u8, text: &str) -> String {
    let shape = format!(r#"<w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="3"/></w:numPr>"#);
    line(&shape, &run("", text))
}

fn cell(shape: &str, text: &str) -> String {
    format!(
        "<w:tc><w:tcPr>{shape}</w:tcPr>{}</w:tc>",
        line("", &run("", text))
    )
}

fn body() -> String {
    let picture = |id: &str, name: &str| {
        format!(
            r#"<w:r><w:drawing><wp:extent cx="1905000" cy="9"/><wp:docPr descr="{name}"/><a:blip r:embed="{id}"/></w:drawing></w:r>"#
        )
    };
    let first = run("<w:b/>", "Bold")
        + &run(r#"<w:b w:val="0"/><w:i/>"#, " &lt;leaning&gt; &amp; ")
        + "<w:del><w:r><w:delText>never</w:delText><w:t>never</w:t></w:r></w:del>"
        + r#"<w:hyperlink r:id="r2"><w:r><w:t>weather</w:t></w:r></w:hyperlink>"#
        + r#"<w:r><w:footnoteReference w:id="2"/></w:r>"#;
    let table = format!(
        "<w:tbl><w:tr><w:trPr><w:tblHeader/></w:trPr>{}</w:tr><w:tr>{}{}</w:tr><w:tr>{}{}</w:tr></w:tbl>",
        cell(r#"<w:gridSpan w:val="2"/>"#, "Head"),
        cell(r#"<w:vMerge w:val="restart"/>"#, "tall"),
        cell("", "a"),
        cell("<w:vMerge/>", ""),
        cell("", "b"),
    );
    [
        styled("T", "Winter plan"),
        styled("V1", "Chapter one 2"),
        styled("V1", "Chapter two 3"),
        r#"<w:commentRangeStart w:id="4"/>"#.to_owned(),
        styled("Own", "Before the frost"),
        r#"<w:commentRangeEnd w:id="4"/>"#.to_owned(),
        line("", &first),
        item(0, "Close"),
        item(1, "Pier A"),
        item(0, "Tell"),
        table,
        styled("C", "stop"),
        styled("C", "  wait 10"),
        line("", &picture("r1", "The pier")),
        line("", &picture("r3", "A drawing")),
    ]
    .concat()
}

const REMARKS: &str = r#"<w:comments>
<w:comment w:id="4" w:author="Nora Quay" w:date="2024-03-05T09:30:00Z"><w:p w14:paraId="A1"><w:r><w:t>Which </w:t></w:r><w:r><w:t>week?</w:t></w:r></w:p><w:p w14:paraId="A2"><w:r><w:t>Please ask</w:t></w:r></w:p></w:comment>
<w:comment w:id="5" w:author="Tom Reed" w:date="2024-03-06T10:00:00"><w:p w14:paraId="B1"><w:r><w:t>The second</w:t></w:r></w:p></w:comment>
<w:comment w:id="6" w:author="Tom Reed"><w:p w14:paraId="C1"/></w:comment></w:comments>"#;
const THREADS: &str = r#"<w15:commentsEx><w15:commentEx w15:paraId="A2" w15:done="1"/><w15:commentEx w15:paraId="B1" w15:paraIdParent="A2" w15:done="0"/></w15:commentsEx>"#;

fn document() -> Vec<u8> {
    let body = format!("<w:document><w:body>{}</w:body></w:document>", body());
    zipped(&[
        ("word/document.xml", body.as_bytes()),
        ("word/styles.xml", STYLES.as_bytes()),
        ("word/numbering.xml", NUMBERING.as_bytes()),
        ("word/_rels/document.xml.rels", LINKS.as_bytes()),
        ("word/footnotes.xml", NOTES.as_bytes()),
        ("word/comments.xml", REMARKS.as_bytes()),
        ("word/commentsExtended.xml", THREADS.as_bytes()),
        ("word/media/image1.png", PNG),
        ("word/media/drawing.emf", b"old"),
    ])
}

fn send(wiki: &mut Wiki, name: &str, bytes: &[u8]) -> Answer {
    wiki.app
        .stand_ins()
        .attach(name, "application/octet-stream", bytes);
    wiki.post("/spaces/TEAM/import", json!({}))
}

fn blocks(doc: &Value) -> &[Value] {
    doc["content"].as_array().expect("a list")
}

fn brought_in(wiki: &mut Wiki) -> Value {
    wiki.space("team", json!({}));
    let answer = send(wiki, "plan.docx", &document());
    assert!(matches!(answer, Answer::Redirect(_)), "{answer:?}");
    newest(wiki, "Winter plan")
}

fn newest(wiki: &mut Wiki, title: &str) -> Value {
    let tree = wiki.props("/spaces/TEAM/pages")["frame"]["tree"].clone();
    let list = json!({"content": tree});
    let ids = blocks(&list).iter().filter(|node| node["title"] == title);
    let id = ids.filter_map(|node| node["id"].as_i64()).max();
    wiki.props(&format!("/pages/{}", id.expect("the page is there")))
}

#[test]
fn a_word_document_keeps_its_headings_lists_and_tables() {
    let mut wiki = Wiki::start();
    let shown = brought_in(&mut wiki);
    let doc = &shown["doc"];
    let kinds: Vec<&str> = blocks(doc)
        .iter()
        .map(|block| block["type"].as_str().expect("a type"))
        .collect();
    let wanted = "toc heading paragraph paragraph paragraph paragraph table codeBlock paragraph paragraph pageBreak paragraph";
    assert_eq!(kinds.join(" "), wanted);
    let lists: Vec<(&Value, &Value)> = blocks(doc)[3..6]
        .iter()
        .map(|item| {
            let list = &item["attrs"]["list"];
            (&list["kind"], &list["level"])
        })
        .collect();
    let wanted = json!([["ordered", 0], ["bullet", 1], ["ordered", 0]]);
    assert_eq!(json!(lists), wanted);
    let table = blocks(&blocks(doc)[6]);
    assert_eq!(table[0]["attrs"]["header"], true);
    assert_eq!(table[0]["content"][0]["attrs"]["colspan"], 2);
    assert_eq!(table[1]["content"][0]["attrs"]["rowspan"], 2);
    assert_eq!(table[2]["content"].as_array().map(Vec::len), Some(1));
}

#[test]
fn a_word_document_becomes_a_page_with_its_pictures() {
    let mut wiki = Wiki::start();
    let shown = brought_in(&mut wiki);
    let doc = &shown["doc"];
    let text = to_string(doc).expect("JSON");
    assert!(text.contains("stop\\n  wait 10"), "{text}");
    assert!(text.contains(" <leaning> & "), "{text}");
    assert!(text.contains("https://example.com/?a=1&b=2"));
    assert!(text.contains("Only in winter") && text.contains("A drawing"));
    assert!(!text.contains("never") && !text.contains("Chapter one"));
    let files = shown["attachments"].as_array().expect("a list");
    assert_eq!(files.len(), 1);
    let source = format!("upload:{}", files[0]["blob"].as_str().expect("an id"));
    assert!(text.contains(&source));
    let picture = &blocks(&blocks(doc)[8])[0]["attrs"];
    assert_eq!(
        (&picture["width"], &picture["height"]),
        (&json!(150), &json!(60))
    );
}

#[test]
fn the_comments_of_a_word_document_come_along() {
    let mut wiki = Wiki::start();
    let shown = brought_in(&mut wiki);
    let comments = shown["comments"].as_array().expect("a list");
    assert_eq!(comments.len(), 2);
    let (first, reply) = (&comments[0], &comments[1]);
    assert_eq!(first["origin"], "Nora Quay");
    assert_eq!(first["quote"], "Before the frost");
    assert_eq!(first["created_at"], "2024-03-05T09:30:00Z");
    assert_eq!(
        first["body"]["content"][0]["content"][0]["text"],
        "Which week?"
    );
    assert!(first["resolved_at"].is_string());
    assert_eq!(reply["parent"], first["id"]);
    assert_eq!(reply["origin"], "Tom Reed");
}

#[test]
fn a_word_document_with_too_many_comments_says_how_many_are_missing() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let one =
        r#"<w:comment w:author="Nora Quay"><w:p><w:r><w:t>Why?</w:t></w:r></w:p></w:comment>"#;
    let body = format!("<w:document><w:body>{}</w:body></w:document>", body());
    let remarks = format!("<w:comments>{}</w:comments>", one.repeat(1003));
    let file = zipped(&[
        ("word/document.xml", body.as_bytes()),
        ("word/comments.xml", remarks.as_bytes()),
    ]);
    assert!(matches!(
        send(&mut wiki, "plan.docx", &file),
        Answer::Redirect(_)
    ));
    let hits = wiki.props("/search?q=brought&kind=comment")["hits"].clone();
    assert_eq!(hits[0]["editor"], "plan.docx");
    let told = "The file has 3 more comments. They were not brought in.";
    assert_eq!(hits[0]["excerpt"], told);
}

#[test]
fn a_broken_word_document_is_refused_and_leaves_nothing() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let empty = zipped(&[("other.xml", b"<a/>")]);
    let before = wiki.titles("/spaces/TEAM/pages", "frame");
    for bytes in [b"no archive".as_slice(), &empty] {
        assert!(is_refused(&send(&mut wiki, "plan.docx", bytes)));
    }
    assert_eq!(wiki.titles("/spaces/TEAM/pages", "frame"), before);
}

#[test]
fn a_word_document_that_is_too_long_is_refused_in_plain_words() {
    let mut wiki = Wiki::start();
    wiki.space("team", json!({}));
    let long = line("", &run("", &"wind and water ".repeat(100))).repeat(3000);
    let body = format!("<w:document><w:body>{long}</w:body></w:document>");
    let file = zipped(&[("word/document.xml", body.as_bytes())]);
    let answer = send(&mut wiki, "plan.docx", &file);
    assert!(is_refused(&answer));
    let told = format!("{answer:?}");
    assert!(
        told.contains("plan.docx is too long for one page"),
        "{told}"
    );
}

fn as_word(wiki: &mut Wiki, path: &str) -> Vec<u8> {
    let Answer::Page(export) = wiki.get(path) else {
        panic!("an export is shown");
    };
    let word = export.files.iter().find(|file| file.key == "word");
    let blob = stored(word.expect("the Word file"));
    let held = wiki.app.stand_ins();
    held.blob(&blob).expect("stored").0.to_vec()
}

fn told(node: &Value) -> Value {
    let attrs = &node["attrs"];
    let named =
        |names: &[&str]| -> Vec<Value> { names.iter().map(|name| attrs[*name].clone()).collect() };
    let inside: Vec<Value> = node["content"]
        .as_array()
        .into_iter()
        .flatten()
        .map(told)
        .collect();
    json!([
        node["type"],
        node["text"],
        node["marks"],
        attrs["list"]["kind"],
        named(&["level", "colspan", "rowspan", "header", "width", "height"]),
        inside
    ])
}

#[test]
fn a_page_exported_to_word_comes_back_the_same() {
    let mut wiki = Wiki::start();
    let first = brought_in(&mut wiki);
    let bytes = as_word(&mut wiki, &format!("/pages/{}/export", first["page"]["id"]));
    let answer = send(&mut wiki, "back.docx", &bytes);
    assert!(matches!(answer, Answer::Redirect(_)), "{answer:?}");
    let second = newest(&mut wiki, "Winter plan");
    let kept = |shown: &Value| -> Vec<Value> {
        let is_text = |block: &&Value| match block["type"].as_str() {
            Some("paragraph") => !block["content"].is_null(),
            kind => kind != Some("pageBreak"),
        };
        blocks(&shown["doc"])
            .iter()
            .filter(is_text)
            .map(told)
            .collect()
    };
    assert_ne!(second["page"]["id"], first["page"]["id"]);
    assert_eq!(kept(&second), kept(&first));
}

#[test]
fn a_space_exported_to_word_has_a_list_of_its_pages() {
    let mut wiki = Wiki::start();
    let space = wiki.space("team", json!({}));
    let code = json!({"type": "codeBlock", "content": [{"type": "text", "text": "a < b\n\tc"}]});
    let panel = json!({"type": "panel", "attrs": {"kind": "warning"}, "content": [crate::kit::paragraph("Wind")]});
    let page = wiki.page(space, None, "Tide & time", "x");
    wiki.publish(
        page,
        "Tide & time",
        json!({"type": "doc", "content": [code, panel]}),
    );
    let files = unzipped(as_word(&mut wiki, "/spaces/TEAM/export/1"));
    assert_eq!(files[0].0, "[Content_Types].xml");
    let body = files.iter().find(|file| file.0 == "word/document.xml");
    let text = String::from_utf8(body.expect("the text").1.clone()).expect("UTF-8");
    let at = |part: &str| {
        text.find(part)
            .unwrap_or_else(|| panic!("{part} is missing"))
    };
    assert!(at("w:anchor=\"m2\"") < at("w:name=\"m2\""));
    assert!(at("pageBreakBefore") < at("Tide &amp; time</w:t></w:r><w:bookmarkEnd"));
    assert!(at("a &lt; b") < at("BF8700") && at("BF8700") < at("Wind"));
}
