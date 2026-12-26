use super::*;

const PAGE: &str = "BT /F1 12 Tf 72 700 Td (Harbour) Tj 60 0 Td (lease) Tj 0 -14 Td \
    [(ber) -10 (th) -600 (seven)] TJ ET q 1 0 0 1 0 -90 cm BT /F1 12 Tf 72 700 Td <0001> Tj ET Q";
const MAP: &str = "1 begincodespacerange <00> <FF> endcodespacerange 1 beginbfrange \
    <20> <7E> <0020> endbfrange 2 beginbfchar <01> <00660069> <00> <> endbfchar";

fn pdf(content: &str, about: &str) -> Vec<u8> {
    let page = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R 2 0 R] /Resources << /Font << /F1 4 0 R >> >> >> endobj\n\
         3 0 obj << /Type /Page /Contents 5 0 R >> endobj\n\
         4 0 obj << /Type /Font /Subtype /TrueType /ToUnicode 6 0 R /FirstChar 32 >> endobj\n\
         5 0 obj << /Length 9 {about} >>\nstream\n"
    );
    let map = format!(
        "\nendstream endobj\n6 0 obj << /Length 1 >>\nstream\n{MAP}\nendstream endobj\n%%EOF"
    );
    [page.as_bytes(), content.as_bytes(), map.as_bytes()].concat()
}

fn little(number: usize, count: usize) -> Vec<u8> {
    number.to_le_bytes()[..count].to_vec()
}

fn zip(files: &[(&str, &str)]) -> Vec<u8> {
    let mut all = Vec::new();
    let mut list = Vec::new();
    for (name, text) in files {
        let sizes = [little(text.len(), 4), little(text.len(), 4)].concat();
        let start = all.len();
        all.extend([b"PK\x03\x04".to_vec(), vec![0; 14], sizes.clone()].concat());
        all.extend([little(name.len(), 2), vec![0; 2]].concat());
        all.extend([name.as_bytes(), text.as_bytes()].concat());
        list.extend([b"PK\x01\x02".to_vec(), vec![0; 16], sizes].concat());
        list.extend([little(name.len(), 2), vec![0; 12], little(start, 4)].concat());
        list.extend(name.as_bytes());
    }
    let end = [vec![0; 8], little(list.len(), 4), little(all.len(), 4)].concat();
    [all, list, b"PK\x05\x06".to_vec(), end, vec![0; 2]].concat()
}

fn told(kind: Kind, bytes: &[u8]) -> String {
    unpacked(kind, bytes).text
}

#[test]
fn a_pdf_is_read_line_by_line_with_its_gaps() {
    let text = told(Kind::Pdf, &pdf(PAGE, ""));
    assert_eq!(text, "Harbour lease\nberth seven\nfi");
}

#[test]
fn a_locked_or_strange_pdf_says_nothing() {
    let locked = [pdf(PAGE, ""), b"trailer << /Encrypt 9 0 R >>".to_vec()].concat();
    assert_eq!(told(Kind::Pdf, &locked), "");
    assert_eq!(told(Kind::Pdf, &pdf(PAGE, "/Filter /LZWDecode")), "");
    assert_eq!(told(Kind::Pdf, b"no pdf at all"), "");
}

#[test]
fn a_document_a_table_and_slides_are_read() {
    let words = "<w:p><w:r><w:t>Rent &amp; berth</w:t></w:r><w:instrText>PAGE</w:instrText></w:p>\
                 <w:p><w:t xml:space=\"preserve\">M&#228;rz </w:t></w:p>";
    let words = zip(&[("word/document.xml", words)]);
    assert_eq!(told(Kind::Office, &words), "Rent & berth\nMärz");

    let sheet = "<row><c r=\"A1\" t=\"s\"><v>1</v></c><c r=\"B1\"><f>1+1</f><v>2</v></c></row>";
    let shared = "<sst><si><t>No</t></si><si><r><t>Ber</t></r><r><t>th</t></r></si></sst>";
    let table = zip(&[
        ("xl/worksheets/sheet1.xml", sheet),
        ("xl/sharedStrings.xml", shared),
    ]);
    assert_eq!(told(Kind::Office, &table), "Berth\t2");

    let slides = zip(&[
        ("ppt/slides/slide10.xml", "<a:p><a:t>Ten</a:t></a:p>"),
        ("ppt/slides/slide2.xml", "<a:p><a:t>Two</a:t></a:p>"),
    ]);
    assert_eq!(told(Kind::Office, &slides), "Two\nTen");

    let open = zip(&[("content.xml", "<text:p>Open <b>words</b></text:p>")]);
    assert_eq!(told(Kind::Office, &open), "Open words");
}

#[test]
fn broken_files_never_stop_the_reader() {
    let table = zip(&[
        (
            "xl/worksheets/sheet1.xml",
            "<row><c t=\"s\"><v>0</v></c></row>",
        ),
        ("xl/sharedStrings.xml", "<si><t>&#x41;&bad</t></si>"),
    ]);
    let both = [(Kind::Pdf, pdf(PAGE, "")), (Kind::Office, table)];
    for (kind, bytes) in both {
        for place in 0..bytes.len() {
            told(kind, &bytes[..place]);
            for change in [0, b'(', b'<', b'9', 0xff] {
                let mut broken = bytes.clone();
                broken[place] = change;
                told(kind, &broken);
            }
        }
    }
}
