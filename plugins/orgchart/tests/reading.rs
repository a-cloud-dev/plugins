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
