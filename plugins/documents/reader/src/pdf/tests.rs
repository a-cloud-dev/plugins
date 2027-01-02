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
        Err(Trouble::TooLarge) => match unfolded(bytes) {
            Some(picture) => picture,
            None => panic!("not unfolded"),
        },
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
    let letter = opened(include_bytes!("../../../tests/sheets/letter.pdf"));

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
    let mixed = opened(include_bytes!("../../../tests/sheets/mixed.pdf"));
    let empty = opened(include_bytes!("../../../tests/sheets/empty.pdf"));

    assert!(matches!(mixed.look(0), Some(Sight::Text(_))));
    assert!(matches!(
        mixed.look(1),
        Some(Sight::Scan { share: 99.., .. })
    ));
    assert_eq!(empty.look(0), Some(Sight::Text(String::new())));
}

#[test]
fn a_scan_has_the_same_picture_in_every_kind_and_turn() {
    let fax = pictured(include_bytes!("../../../tests/sheets/fax.pdf"));
    let turned = pictured(include_bytes!("../../../tests/sheets/turned.pdf"));
    let colour = pictured(include_bytes!("../../../tests/sheets/colour.pdf"));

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
        &include_bytes!("../../../tests/sheets/colour.pdf")[..],
        &include_bytes!("../../../tests/sheets/lying.pdf")[..],
    ] {
        let whole = pictured(sheet);

        let Some(unfolded) = unfolded(sheet) else {
            panic!("not unfolded");
        };

        assert_eq!(difference(&whole, &unfolded), 0);
    }
}

#[test]
fn a_scan_packed_in_letters_goes_row_by_row() {
    let fax = include_bytes!("../../../tests/sheets/fax.pdf");
    assert!(matches!(opened(fax).picture(0), Err(Trouble::TooLarge)));
    assert!(unfolded(fax).is_some());
}

struct Kind {
    space: &'static str,
    bits: usize,
    predictor: usize,
}

const WIDE: usize = 1100;
const HIGH: usize = 1500;

fn lines(kind: &Kind, fax: &Picture) -> (Vec<Vec<u8>>, usize) {
    let dark = |x: usize, y: usize| fax.grey[(y + 200) * fax.width + x + 200] < 128;
    let mut lines = Vec::new();
    for y in 0..HIGH {
        let mut line = Vec::new();
        for x in 0..WIDE {
            match (kind.space.contains("Indexed"), kind.space.contains("RGB")) {
                (true, _) if kind.bits == 8 => line.push(u8::from(!dark(x, y))),
                (true, _) if x % 2 == 0 => line.push(u8::from(!dark(x, y)) << 4),
                (true, _) => line[x / 2] |= u8::from(!dark(x, y)),
                (_, true) if dark(x, y) => line.extend([90, 20, (x % 40) as u8]),
                (_, true) => line.extend([250, 240, 200 + (y % 40) as u8]),
                _ => line.push(if dark(x, y) { 40 } else { 200 + (x % 40) as u8 }),
            }
        }
        lines.push(line);
    }
    (
        lines,
        if kind.space.contains("RGB") && !kind.space.contains("Indexed") {
            3
        } else {
            1
        },
    )
}

fn foretold(lines: &[Vec<u8>], step: usize, predictor: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for (y, line) in lines.iter().enumerate() {
        let filter = if predictor == 15 {
            y % 5
        } else {
            predictor / 2
        };
        if predictor == 15 {
            out.push(filter as u8);
        }
        for (x, dot) in line.iter().enumerate() {
            let at = |line: &Vec<u8>, x: Option<usize>| x.map_or(0, |x| i32::from(line[x]));
            let above = |x| y.checked_sub(1).map_or(0, |y| at(&lines[y], x));
            let left = x.checked_sub(step);
            let (a, b, c) = (at(line, left), above(Some(x)), above(left));
            let guess = a + b - c;
            let near = [a, b, c].into_iter().min_by_key(|one| (guess - one).abs());
            let told = [0, a, b, (a + b) / 2, near.unwrap_or(0)][filter];
            out.push(dot.wrapping_sub(told as u8));
        }
    }
    out
}

fn sheet(kind: &Kind, short: usize) -> Vec<u8> {
    let fax = pictured(include_bytes!("../../../tests/sheets/fax.pdf"));
    let (lines, colours) = lines(kind, &fax);
    let Kind {
        space,
        bits,
        predictor,
    } = kind;
    let plain = foretold(&lines, colours, *predictor);
    let mut packed = miniz_oxide::deflate::compress_to_vec_zlib(&plain, 6);
    packed.truncate(packed.len() - short);
    let decode = if colours == 3 {
        "/Decode[0 1 0 1 0 1]"
    } else {
        ""
    };
    let show = "q 550 0 0 750 0 0 cm /I Do Q";
    let mut pdf = format!(
        "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
         2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
         3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 550 750]/Contents 4 0 R\
         /Resources<</XObject<</I 5 0 R>>>>>>endobj\n\
         4 0 obj<</Length {}>>stream\n{show}\nendstream endobj\n\
         5 0 obj<</Type/XObject/Subtype/Image/Width {WIDE}/Height {HIGH}/ColorSpace{space}\
         /BitsPerComponent {bits}/Filter/FlateDecode{decode}/DecodeParms<</Predictor {predictor}\
         /Colors {colours}/BitsPerComponent {bits}/Columns {WIDE}>>/Length {}>>stream\n",
        show.len(),
        packed.len()
    )
    .into_bytes();
    pdf.extend(packed);
    pdf.extend(b"\nendstream endobj\ntrailer<</Size 6/Root 1 0 R>>\n%%EOF");
    pdf
}

#[test]
fn a_scan_kept_without_loss_is_unfolded_to_the_same_picture() {
    let table = "[/Indexed/DeviceRGB 1<5A1414FAF0D2>]";
    for (space, bits, predictor) in [
        ("/DeviceRGB", 8, 1),
        ("/DeviceRGB", 8, 2),
        ("/DeviceRGB", 8, 15),
        ("/DeviceGray", 8, 15),
        (table, 8, 1),
        (table, 4, 15),
    ] {
        let kind = Kind {
            space,
            bits,
            predictor,
        };
        let sheet = sheet(&kind, 0);
        let whole = pictured(&sheet);

        let Some(unfolded) = unfolded(&sheet) else {
            panic!("{space} {bits} {predictor} is not unfolded");
        };

        let most = whole.grey.iter().zip(&unfolded.grey);
        let most = most.map(|(one, two)| one.abs_diff(*two)).max();
        assert!(most <= Some(1), "{space} {bits} {predictor}: {most:?}");
    }
}

#[test]
fn a_scan_that_breaks_off_is_no_picture() {
    let kind = Kind {
        space: "/DeviceRGB",
        bits: 8,
        predictor: 15,
    };

    assert!(unfolded(&sheet(&kind, 4_000)).is_none());
}

#[test]
fn what_cannot_be_opened_says_why() {
    let locked = include_bytes!("../../../tests/sheets/locked.pdf");
    let letter = include_bytes!("../../../tests/sheets/letter.pdf");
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
