use std::io::Write;

use orgchart::import::heads::{self, Row};
use orgchart::import::read;

fn rows(bytes: &[u8]) -> Vec<Row> {
    let cells = read::of_bytes(bytes).expect("a table");
    heads::rows(cells).expect("rows")
}

#[test]
fn every_common_separator_is_understood() {
    for sign in [",", ";", "\t"] {
        let text = ["Full Name", "Job Title", "Reports to"].join(sign)
            + "\n"
            + &["Ada", "Smith", "Ben"].join(sign);
        let found = rows(text.as_bytes());
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].title.as_str(), found[0].lead.as_str()),
            ("Smith", "Ben")
        );
    }
}

#[test]
fn quotes_line_breaks_and_a_mark_at_the_start_are_understood() {
    let text = "\u{feff}Name;Titel\r\n\"Ada; Berg\";\"Head\nof all\"\r\n\r\n";
    let found = rows(text.as_bytes());
    assert_eq!(
        (found[0].name.as_str(), found[0].title.as_str()),
        ("Ada; Berg", "Head of all")
    );
    assert_eq!(found.len(), 1);
}

#[test]
fn unicode_text_of_excel_is_understood() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "Name\tOrt\nJürgen\tKöln\n".encode_utf16() {
        bytes.extend(unit.to_le_bytes());
    }
    let found = rows(&bytes);
    assert_eq!(
        (found[0].name.as_str(), found[0].place.as_str()),
        ("Jürgen", "Köln")
    );
}

#[test]
fn days_are_read_as_people_write_them() {
    for (written, day) in [
        ("3.4.2021", "2021-04-03"),
        ("4/3/2021", "2021-04-03"),
        ("2021-04-03", "2021-04-03"),
        ("2021-04-03T00:00:00", "2021-04-03"),
    ] {
        let found = rows(format!("Name,Eintritt\nAda,{written}\n").as_bytes());
        assert_eq!(found[0].since, day);
    }
}

pub fn workbook(sheet: impl Fn(&mut dyn Write)) -> Vec<u8> {
    let mut book = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    let mut put = |name: &str, fill: &dyn Fn(&mut dyn Write)| {
        book.start_file(name, options).expect("a part");
        fill(&mut book);
    };
    let text = |words: &'static str| {
        move |to: &mut dyn Write| to.write_all(words.as_bytes()).expect("written")
    };
    put(
        "[Content_Types].xml",
        &text(r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#),
    );
    put(
        "xl/workbook.xml",
        &text(
            r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="A" sheetId="1" r:id="r1"/></sheets></workbook>"#,
        ),
    );
    put(
        "xl/_rels/workbook.xml.rels",
        &text(
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
    );
    put("xl/worksheets/sheet1.xml", &|to| {
        to.write_all(br#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#).expect("written");
        sheet(to);
        to.write_all(b"</sheetData></worksheet>").expect("written");
    });
    book.finish().expect("a workbook").into_inner()
}

#[test]
fn a_workbook_with_more_cells_than_one_request_can_read_is_refused() {
    let wide = |rows: u32| {
        workbook(|to| {
            for at in 1..=rows {
                let cells: String = (b'A'..=b'T')
                    .map(|column| cell(&format!("{}{at}", char::from(column)), "Name"))
                    .collect();
                to.write_all(row(at, &cells).as_bytes()).expect("written");
            }
        })
    };
    assert_eq!(
        read::of_bytes(&wide(2_900)).map(|rows| rows.len()).ok(),
        Some(2_900)
    );
    let why = read::of_bytes(&wide(3_300))
        .expect_err("too large")
        .message()
        .to_string();
    assert!(why.contains("CSV"), "{why}");
}

pub fn cell(at: &str, words: &str) -> String {
    format!(r#"<c r="{at}" t="inlineStr"><is><t>{words}</t></is></c>"#)
}

pub fn row(at: u32, cells: &str) -> String {
    format!(r#"<row r="{at}">{cells}</row>"#)
}

#[test]
fn a_cell_at_the_far_end_of_a_sheet_costs_nothing() {
    let book = workbook(|to| {
        let head = row(1, &cell("A1", "Name"));
        let one = row(1_048_575, &cell("A1048575", "Ada"));
        let far = row(1_048_576, &cell("XFD1048576", "x"));
        to.write_all((head + &one + &far).as_bytes())
            .expect("written");
    });
    let found = rows(&book);
    assert_eq!((found.len(), found[0].name.as_str()), (1, "Ada"));
}

#[test]
fn a_workbook_that_swells_is_refused_before_it_is_read() {
    let book = workbook(|to| {
        for _ in 0..200 {
            to.write_all(&[b' '; 1 << 20]).expect("written");
        }
    });
    assert!(book.len() < 1 << 20);
    let why = read::of_bytes(&book)
        .expect_err("too large")
        .message()
        .to_string();
    assert!(why.contains("too large"), "{why}");
}

#[test]
fn a_workbook_of_countless_cells_is_refused() {
    let book = workbook(|to| {
        for at in 1..=9_000 {
            let cells = cell("A1", "x").replace("A1", &format!("A{at}"));
            to.write_all(row(at, &cells).as_bytes()).expect("written");
        }
    });
    let why = read::of_bytes(&book)
        .expect_err("too long")
        .message()
        .to_string();
    assert!(why.contains("6,000 rows"), "{why}");
}

#[test]
fn an_old_workbook_is_refused_with_the_way_out() {
    let why = read::of_bytes(&[0xD0, 0xCF, 0x11, 0xE0, 0, 0])
        .expect_err("old")
        .message()
        .to_string();
    assert!(why.contains(".xlsx"), "{why}");
}
