use super::{Document, Sight, Trouble, Unfolding};
use crate::reading::Picture;

fn opened(bytes: &[u8]) -> Document {
    match Document::open(bytes.to_vec()) {
        Ok(document) => document,
        Err(trouble) => panic!("{trouble:?}"),
    }
}

fn pictured(bytes: &[u8]) -> Picture {
    match opened(bytes).picture(0) {
        Ok(picture) => picture,
        Err(trouble) => panic!("{trouble:?}"),
    }
}

fn difference(one: &Picture, two: &Picture) -> u64 {
    assert_eq!((one.width, one.height), (two.width, two.height));
    let pairs = one.grey.iter().zip(&two.grey);
    let sum: u64 = pairs.map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
    sum / one.grey.len() as u64
}

#[test]
fn a_written_page_gives_its_lines_as_they_stand() {
    let letter = opened(include_bytes!("../../tests/sheets/letter.pdf"));

    let first = letter.look(0);
    let second = letter.look(1);

    assert_eq!(letter.pages(), 2);
    let lines = [
        "Stadtwerke Möwenbucht",
        "Frau Käthe Süßmilch",
        "Änderung Ihres Vertrages Nr. 4711-08",
        "Der neue Grundpreis beträgt 11,90 Euro im Monat.",
        "Mit freundlichen Grüßen, Björn Ölmann",
    ];
    assert_eq!(first, Some(Sight::Text(lines.join("\n"))));
    let end = "Seite zwei nennt den Zählerstand 20815 und sonst nichts.";
    assert_eq!(second, Some(Sight::Text(end.to_owned())));
    assert_eq!(letter.look(2), None);
}

#[test]
fn a_page_that_is_a_picture_is_told_from_written_and_empty_ones() {
    let mixed = opened(include_bytes!("../../tests/sheets/mixed.pdf"));
    let empty = opened(include_bytes!("../../tests/sheets/empty.pdf"));

    assert!(matches!(mixed.look(0), Some(Sight::Text(_))));
    assert!(matches!(
        mixed.look(1),
        Some(Sight::Scan { share: 99.., .. })
    ));
    assert_eq!(empty.look(0), Some(Sight::Text(String::new())));
}

#[test]
fn a_scan_has_the_same_picture_in_every_kind_and_turn() {
    let fax = pictured(include_bytes!("../../tests/sheets/fax.pdf"));
    let turned = pictured(include_bytes!("../../tests/sheets/turned.pdf"));
    let colour = pictured(include_bytes!("../../tests/sheets/colour.pdf"));

    assert_eq!((fax.width, fax.height), (1654, 2339));
    assert!(difference(&fax, &turned) < 2);
    assert!(difference(&fax, &colour) < 40);
}

fn unfolded(bytes: &[u8]) -> Option<Picture> {
    let document = opened(bytes);
    let (photo, place) = document.photo(0)?;
    let mut unfolding = Unfolding::new(&photo.bytes, place)?;
    while unfolding.goes_on()? {}
    unfolding.finished()
}

#[test]
fn a_photo_unfolded_row_by_row_is_the_same_picture() {
    for sheet in [
        &include_bytes!("../../tests/sheets/colour.pdf")[..],
        &include_bytes!("../../tests/sheets/lying.pdf")[..],
    ] {
        let whole = pictured(sheet);

        let Some(unfolded) = unfolded(sheet) else {
            panic!("not unfolded");
        };

        assert_eq!(difference(&whole, &unfolded), 0);
    }
    assert!(unfolded(include_bytes!("../../tests/sheets/fax.pdf")).is_none());
}

#[test]
fn what_cannot_be_opened_says_why() {
    let locked = include_bytes!("../../tests/sheets/locked.pdf");
    let letter = include_bytes!("../../tests/sheets/letter.pdf");
    let trouble = |bytes: &[u8]| Document::open(bytes.to_vec()).err();

    assert_eq!(trouble(locked), Some(Trouble::Locked));
    assert_eq!(trouble(b"no document"), Some(Trouble::Damaged));
    assert_eq!(trouble(b""), Some(Trouble::Damaged));
    for length in (0..letter.len()).step_by(97) {
        if let Ok(document) = Document::open(letter[..length].to_vec()) {
            let _ = document.look(0);
            let _ = document.picture(0);
        }
    }
}
