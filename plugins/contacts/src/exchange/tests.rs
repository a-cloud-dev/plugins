use super::{decode, sheet, table};
use crate::vcard::{Address, Fields, Labeled};

fn read(text: &str) -> Vec<Fields> {
    let found = table::read(text, 100).expect("a table");
    let rows = found.rows.iter();
    rows.map(|row| table::person(&found.columns, row)).collect()
}

fn ada() -> Fields {
    Fields {
        given: "Ada".to_owned(),
        family: "Berg".to_owned(),
        company: "Harbour, Ltd".to_owned(),
        job: "Pilot".to_owned(),
        department: "Piers".to_owned(),
        birthday: "1980-04-12".to_owned(),
        notes: "one\n\"two\"".to_owned(),
        labels: vec!["Crew".to_owned(), "Night".to_owned()],
        starred: true,
        emails: vec![
            Labeled::new("work", "ada@example.org"),
            Labeled::new("Boat", "boat@example.org"),
        ],
        phones: vec![Labeled::new("mobile", "+49 170 1234567")],
        sites: vec![Labeled::new("other", "https://example.org")],
        dates: vec![Labeled::new("anniversary", "2011-09-03")],
        relations: vec![Labeled::new("spouse", "Ben")],
        custom: vec![Labeled::new("Shoe size", "39")],
        addresses: vec![Address {
            label: "home".to_owned(),
            street: "Quay 1".to_owned(),
            city: "Kiel".to_owned(),
            ..Address::default()
        }],
        ..Fields::default()
    }
}

#[test]
fn what_was_exported_for_google_comes_back_the_same() {
    let (rows, widths) = sheet::google(&[ada(), Fields::default()]);
    let text = sheet::google_head(&widths) + &rows;
    assert_eq!(read(&text)[0], ada());
}

#[test]
fn what_was_exported_for_outlook_keeps_the_known_columns() {
    let found = read(&(sheet::outlook_head() + &sheet::outlook(&[ada()]))).remove(0);
    assert_eq!(found.given, "Ada");
    assert_eq!(found.phones, ada().phones);
    assert_eq!(found.birthday, "1980-04-12");
    assert_eq!(found.addresses, ada().addresses);
    assert_eq!(found.labels, ada().labels);
}

#[test]
fn german_columns_and_semicolons_are_understood() {
    let text = "Vorname;Nachname;Firma;E-Mail-Adresse;Mobiltelefon;Geburtstag;Ort privat;Lieblingshafen\n\
                Zoë;Müller;Werft;zoe@example.org;0170 1;12.4.1990;Kiel;Oslo\n";
    let found = read(text).remove(0);
    assert_eq!(found.family, "Müller");
    assert_eq!(found.birthday, "1990-04-12");
    assert_eq!(found.addresses[0].city, "Kiel");
    assert_eq!(found.custom, [Labeled::new("Lieblingshafen", "Oslo")]);
}

#[test]
fn several_values_in_one_cell_are_split() {
    let text = "Name,Phone 1 - Type,Phone 1 - Value\nAda Berg,* Work,1234 ::: 5678\n";
    let found = read(text).remove(0);
    assert_eq!(
        found.phones,
        [Labeled::new("work", "1234"), Labeled::new("work", "5678")]
    );
}

#[test]
fn old_encodings_are_read() {
    assert_eq!(decode::text(b"M\xfcller \x80".to_vec()), "Müller €");
    assert_eq!(decode::text(vec![0xff, 0xfe, 0xfc, 0x00]), "ü");
    assert_eq!(decode::text("\u{feff}ü".as_bytes().to_vec()), "ü");
}

#[test]
fn a_table_without_any_known_column_is_refused() {
    assert!(table::read("a,b\n1,2\n", 10).is_none());
}
