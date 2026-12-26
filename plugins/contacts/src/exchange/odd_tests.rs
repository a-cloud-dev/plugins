use super::source::{Source, read_cards};
use super::survey::{CardSurvey, Survey, TableSurvey};
use super::{decode, table};
use crate::vcard::{self, Fields, Labeled};

fn people(bytes: &[u8]) -> Vec<Result<Fields, &'static str>> {
    let mut survey = CardSurvey::default();
    survey.feed(bytes);
    let found = Source::Cards(read_cards(bytes));
    assert_eq!(survey.finish().1, found.len(), "counted as they are read");
    (0..found.len())
        .map(|at| found.node(at).map(|(_, node)| vcard::fields(&node)))
        .collect()
}

fn person(text: &str) -> Fields {
    let mut all = people(format!("BEGIN:VCARD\r\n{text}\r\nEND:VCARD\r\n").as_bytes());
    assert_eq!(all.len(), 1);
    all.remove(0).expect("a person")
}

fn rows(bytes: &[u8]) -> Vec<Fields> {
    let mut survey = TableSurvey::new(bytes);
    survey.feed(bytes);
    let found = table::read(&decode::text(bytes.to_vec()), 100).expect("a table");
    assert_eq!(
        survey.finish().1,
        found.rows.len(),
        "counted as they are read"
    );
    let rows = found.rows.iter();
    rows.map(|row| table::person(&found.columns, row)).collect()
}

#[test]
fn a_card_of_an_old_phone_is_understood() {
    let found = person(
        "VERSION:2.1\r\n\
         N;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:M=C3=BCller;J=C3=BCrgen;;;\r\n\
         FN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:J=C3=BCrgen M=C3=BCller\r\n\
         TEL;CELL;PREF:0170 1234567\r\n\
         TEL;WORK;VOICE:030 555 0101\r\n\
         EMAIL;HOME;INTERNET:juergen@example.org\r\n\
         ADR;HOME;ENCODING=QUOTED-PRINTABLE:;;Hafenstra=DFe 1;Kiel;;24103;\r\n\
         NOTE;ENCODING=QUOTED-PRINTABLE;CHARSET=UTF-8:erste Zeile=0D=0A=\r\n\
         zweite: Zeile; mit Zeichen=\r\n\
         =20am Ende",
    );
    assert_eq!(
        (found.given.as_str(), found.family.as_str()),
        ("Jürgen", "Müller")
    );
    assert_eq!(found.name, "Jürgen Müller");
    assert_eq!(
        found.phones,
        [
            Labeled::new("mobile", "0170 1234567"),
            Labeled::new("work", "030 555 0101")
        ]
    );
    assert_eq!(found.emails, [Labeled::new("home", "juergen@example.org")]);
    assert_eq!(found.addresses[0].street, "Hafenstraße 1");
    assert_eq!(
        found.notes,
        "erste Zeile\nzweite: Zeile; mit Zeichen am Ende"
    );
}

#[test]
fn a_picture_of_an_old_phone_comes_along() {
    let text = "BEGIN:VCARD\r\nVERSION:2.1\r\nN:Berg;Ada\r\nPHOTO;JPEG;ENCODING=BASE64:/9j/\r\n 4AAQ\r\n\r\nTEL;HOME:1\r\nEND:VCARD\r\n";
    let (_, mut node) = Source::Cards(read_cards(text.as_bytes()))
        .node(0)
        .expect("a card");
    let picture = vcard::take_picture(&mut node).expect("a picture");
    assert_eq!(picture.bytes, [0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10]);
    assert_eq!(vcard::fields(&node).phones, [Labeled::new("home", "1")]);
}

#[test]
fn the_first_card_after_a_mark_of_the_encoding_is_not_lost() {
    let text = "\u{feff}BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ada Berg\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ben Cole\r\nEND:VCARD\r\n";
    let names: Vec<_> = people(text.as_bytes())
        .into_iter()
        .flatten()
        .map(|one| one.name)
        .collect();
    assert_eq!(names, ["Ada Berg", "Ben Cole"]);
}

#[test]
fn a_card_that_was_cut_off_keeps_what_it_has() {
    let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ada Berg\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nFN:Ben Cole\r\nTEL:1\r\n";
    let names: Vec<_> = people(text.as_bytes())
        .into_iter()
        .flatten()
        .map(|one| one.name)
        .collect();
    assert_eq!(names, ["Ada Berg", "Ben Cole"]);
}

#[test]
fn a_letter_cut_in_two_by_the_end_of_a_line_is_whole_again() {
    let text = b"BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Zo\xc3\r\n \xab Lund\r\nEND:VCARD\r\n";
    assert_eq!(people(text).remove(0).expect("a person").name, "Zoë Lund");
}

#[test]
fn one_card_in_an_old_encoding_does_not_spoil_the_others() {
    let text = b"BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Zo\xc3\xab Lund\r\nEND:VCARD\r\nBEGIN:VCARD\r\nVERSION:3.0\r\nFN:J\xfcrgen Berg\r\nEND:VCARD\r\n";
    let names: Vec<_> = people(text)
        .into_iter()
        .flatten()
        .map(|one| one.name)
        .collect();
    assert_eq!(names, ["Zoë Lund", "Jürgen Berg"]);
}

#[test]
fn a_note_with_real_line_ends_does_not_spoil_the_card() {
    let found = person("VERSION:3.0\r\nFN:Ada Berg\r\nNOTE:likes boats\r\nand the sea\r\nTEL:1");
    assert_eq!(found.notes, "likes boats\nand the sea");
    assert_eq!(found.phones, [Labeled::new("other", "1")]);
}

#[test]
fn a_card_that_is_right_stays_as_it_was_to_the_letter() {
    let text = "BEGIN:VCARD\r\nVERSION:3.0\r\nitem1.X-ODD;A=\"b;c\":d\r\nFN:Ada\r\n  Berg\r\nEND:VCARD\r\n";
    assert_eq!(read_cards(text.as_bytes()), [text]);
}

#[test]
fn a_table_that_names_its_separator_first_is_read() {
    let found = rows(b"sep=;\r\nVorname;Nachname\r\nAda;Berg\r\nBen;Cole\r\n");
    assert_eq!(found.len(), 2);
    assert_eq!(found[1].family, "Cole");
}

#[test]
fn numbers_kept_as_text_by_a_spreadsheet_lose_their_wrapping() {
    let found = rows(b"First Name,Phone\nAda,\"=\"\"0170 1\"\"\"\n");
    assert_eq!(found[0].phones, [Labeled::new("other", "0170 1")]);
}

#[test]
fn a_table_of_a_mail_program_is_understood() {
    let found = rows(
        "First Name,Last Name,Primary Email,Secondary Email,Home Address,Home ZipCode,Home City,Web Page 1,Birth Year,Birth Month,Birth Day\n\
         Ada,Berg,ada@example.org,boat@example.org,Quay 1,24103,Kiel,https://example.org,1980,4,12\nBen,Cole,,,,,,,,5,3\n"
            .as_bytes(),
    );
    let emails: Vec<_> = found[0]
        .emails
        .iter()
        .map(|one| one.value.as_str())
        .collect();
    assert_eq!(emails, ["ada@example.org", "boat@example.org"]);
    assert_eq!(
        (
            found[0].addresses[0].street.as_str(),
            found[0].addresses[0].code.as_str()
        ),
        ("Quay 1", "24103")
    );
    assert_eq!(found[0].sites.len(), 1);
    assert_eq!(
        (found[0].birthday.as_str(), found[1].birthday.as_str()),
        ("1980-04-12", "--05-03")
    );
    assert!(found[0].custom.is_empty());
}

#[test]
fn a_wide_encoding_without_its_mark_is_seen() {
    let wide = |join: fn(u16) -> [u8; 2]| {
        "Name,Phone\nZoë,1\n"
            .encode_utf16()
            .flat_map(join)
            .collect::<Vec<u8>>()
    };
    for bytes in [wide(u16::to_le_bytes), wide(u16::to_be_bytes)] {
        assert!(decode::is_wide(&bytes));
        assert_eq!(decode::text(bytes), "Name,Phone\nZoë,1\n");
    }
    assert!(!decode::is_wide(b"Name,Phone"));
}

#[test]
fn one_row_in_an_old_encoding_does_not_spoil_the_others() {
    let found = rows(b"Name\nZo\xc3\xab Lund\nJ\xfcrgen Berg\n");
    assert_eq!(
        found
            .iter()
            .map(|one| one.name.as_str())
            .collect::<Vec<_>>(),
        ["Zoë Lund", "Jürgen Berg"]
    );
}

#[test]
fn a_card_of_a_mac_keeps_its_own_labels_dates_and_profiles() {
    let found = person(
        "VERSION:3.0\r\nPRODID:-//Apple Inc.//macOS 14.0//EN\r\nN:Lund;Ida;;;\r\nFN:Ida Lund\r\n\
         ORG:Harbour Ltd;Pilots\r\nTEL;type=CELL;type=VOICE;type=pref:0170 1\r\nTEL;type=IPHONE:0170 2\r\n\
         item1.TEL:030 3\r\nitem1.X-ABLabel:Boathouse\r\n\
         item2.EMAIL;type=INTERNET:ida@example.org\r\nitem2.X-ABLabel:_$!<Other>!$_\r\n\
         item3.ADR;type=HOME;type=pref:;;Quay 1\\nBack door;Kiel;;24103;Germany\r\nitem3.X-ABADR:de\r\n\
         item4.X-ABDATE;type=pref:2010-06-01\r\nitem4.X-ABLabel:_$!<Anniversary>!$_\r\n\
         item5.X-ABRELATEDNAMES:Tom Lund\r\nitem5.X-ABLabel:_$!<Brother>!$_\r\n\
         X-SOCIALPROFILE;type=mastodon:https://social.example/@ida\r\n\
         BDAY;X-APPLE-OMIT-YEAR=1604:1604-03-05",
    );
    let labels: Vec<_> = found.phones.iter().map(|one| one.label.as_str()).collect();
    assert_eq!(labels, ["mobile", "mobile", "Boathouse"]);
    assert_eq!(found.emails, [Labeled::new("other", "ida@example.org")]);
    assert_eq!(
        (found.company.as_str(), found.department.as_str()),
        ("Harbour Ltd", "Pilots")
    );
    assert_eq!(found.addresses[0].code, "24103");
    assert_eq!(found.birthday, "--03-05");
    assert_eq!(found.dates, [Labeled::new("anniversary", "2010-06-01")]);
    assert_eq!(found.relations, [Labeled::new("brother", "Tom Lund")]);
}

#[test]
fn a_company_card_of_a_mac_has_the_name_of_the_company() {
    let found =
        person("VERSION:3.0\r\nN:;;;;\r\nFN:Harbour Ltd\r\nORG:Harbour Ltd;\r\nX-ABShowAs:COMPANY");
    assert_eq!(
        (found.name.as_str(), found.company.as_str()),
        ("Harbour Ltd", "Harbour Ltd")
    );
    assert_eq!(found.department, "");
}

#[test]
fn both_tables_of_google_are_understood() {
    let new = rows(
        "First Name,Middle Name,Last Name,Organization Name,Organization Title,Birthday,Notes,Labels,E-mail 1 - Label,E-mail 1 - Value,E-mail 2 - Label,E-mail 2 - Value,Phone 1 - Label,Phone 1 - Value,Address 1 - Label,Address 1 - Street,Address 1 - City,Address 1 - Postal Code,Relation 1 - Label,Relation 1 - Value,Event 1 - Label,Event 1 - Value,Custom Field 1 - Label,Custom Field 1 - Value\n\
         Ida,,Lund,Harbour Ltd,Pilot, --03-05,\"two\nlines\",Boat ::: * myContacts,* Home,ida@example.org ::: ida@example.net,Work,i@example.com,Mobile,0170 1,Home,Quay 1,Kiel,24103,Brother,Tom Lund,Anniversary,2010-06-01,Berth,12\n"
            .as_bytes(),
    );
    let old = rows(b"Name,Given Name,Family Name,Group Membership,E-mail 1 - Type,E-mail 1 - Value,Organization 1 - Name,Organization 1 - Title\nIda Lund,Ida,Lund,Boat ::: * myContacts,* Work,ida@example.org,Harbour Ltd,Pilot\n");
    for one in [&new[0], &old[0]] {
        assert_eq!(
            (
                one.given.as_str(),
                one.family.as_str(),
                one.company.as_str(),
                one.job.as_str()
            ),
            ("Ida", "Lund", "Harbour Ltd", "Pilot")
        );
        assert_eq!(one.labels, ["Boat"]);
        assert!(
            one.emails
                .iter()
                .any(|mail| mail.value == "ida@example.org")
        );
    }
    assert_eq!(new[0].emails.len(), 3);
    assert_eq!(
        (new[0].birthday.as_str(), new[0].notes.as_str()),
        ("--03-05", "two\nlines")
    );
    assert_eq!(new[0].dates, [Labeled::new("anniversary", "2010-06-01")]);
    assert_eq!(new[0].relations, [Labeled::new("brother", "Tom Lund")]);
    assert_eq!(new[0].custom, [Labeled::new("Berth", "12")]);
}
