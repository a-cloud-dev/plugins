use documents_engine::Reader;

use super::{DOTS, Picture, Sheet, lit, soft, straight};
use crate::pdf::{Document, Unfolding};

fn read(mut picture: Picture) -> String {
    if let Some(soft) = soft(&mut picture) {
        picture = lit(picture, soft);
    }
    let sheet = Sheet::of(straight(picture)).without_rules();
    let (picture, pieces) = sheet.pieces();
    let model = concat!(env!("CARGO_MANIFEST_DIR"), "/../models/deu.traineddata");
    let model = std::fs::read(model).unwrap_or_default();
    let Some(mut reader) = Reader::start(&model) else {
        panic!("no reader");
    };
    let mut text = String::new();
    for piece in pieces {
        text.push(if piece.starts_line { '\n' } else { ' ' });
        let strip = picture.strip(piece.area);
        assert!(reader.open(&strip.grey, strip.width, strip.height, DOTS));
        let whole = documents_engine::Area {
            left: 0,
            top: 0,
            width: strip.width,
            height: strip.height,
        };
        if let Some(line) = reader.line(whole) {
            text.push_str(line.text.trim());
        }
        reader.close();
    }
    text
}

fn unfolded(document: &Document) -> Option<Picture> {
    let (photo, place) = document.photo(0)?;
    let mut unfolding = Unfolding::new(&photo.bytes, place)?;
    while unfolding.goes_on()? {}
    unfolding.finished()
}

fn scanned(bytes: &[u8]) -> Picture {
    let Ok(document) = Document::open(bytes.to_vec()) else {
        panic!("not opened");
    };
    let picture = document.picture(0).ok().or_else(|| unfolded(&document));
    let Some(picture) = picture else {
        panic!("no picture");
    };
    picture
}

#[test]
fn a_scanned_letter_is_read_with_umlauts_and_amounts() {
    for bytes in [
        &include_bytes!("../../../tests/sheets/fax.pdf")[..],
        include_bytes!("../../../tests/sheets/colour.pdf"),
    ] {
        let text = read(scanned(bytes));
        for words in [
            "Käthe Süßmilch",
            "Am Grünen Weg 7",
            "26791 Übersee",
            "11,90",
        ] {
            assert!(text.contains(words), "{words} is missing in {text}");
        }
    }
}

#[test]
fn a_page_without_writing_has_no_pieces() {
    for grey in [0, 128, 255] {
        let Some(blank) = Picture::new(vec![grey; 400 * 300], 400, 300) else {
            panic!("no picture");
        };
        assert_eq!(read(blank).trim(), "");
    }
}

#[test]
fn a_framed_table_with_a_dark_head_on_grey_paper_is_read() {
    let text = read(scanned(include_bytes!("../../../tests/sheets/framed.pdf")));
    for words in [
        "Leistung",
        "Menge",
        "Summe",
        "26.09.2025",
        "1.693,55",
        "3.160,80",
    ] {
        assert!(text.contains(words), "{words} is missing in {text}");
    }
}
