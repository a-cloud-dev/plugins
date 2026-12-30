use super::{LONGEST, cut, read};
use crate::facts;
use crate::pdf::Trouble;

macro_rules! file {
    ($name:literal) => {
        include_bytes!(concat!("../../../tests/sheets/files/", $name)).to_vec()
    };
}

#[test]
fn a_letter_keeps_its_head_its_lines_and_its_pages() {
    for (bytes, is_paged) in [(file!("letter.docx"), true), (file!("letter.odt"), false)] {
        let pages = read(bytes).unwrap();
        let all = pages.concat();
        assert!(pages[0].starts_with("Gartenbau Möwenbucht GmbH\n"), "{all}");
        assert!(all.contains("Hecke & Beet, zweimal\n"), "{all}");
        assert!(all.contains("Gesamtbetrag\t119,00 €\n"), "{all}");
        assert!(all.contains("IBAN DE12 9999"), "{all}");
        assert!(all.contains("Zweite Seite"), "{all}");
        assert_eq!(pages.len() == 2, is_paged, "{pages:?}");
        let leaf = facts::Leaf {
            text: &all,
            sure: None,
        };
        let found = facts::of(&[leaf], "2025-06-01");
        assert_eq!(found.amount, Some(11_900));
        assert_eq!(found.date.as_deref(), Some("2025-03-12"));
    }
}

#[test]
fn a_table_shows_days_and_sums_as_a_person_sees_them() {
    let pages = read(file!("table.xlsx")).unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(
        pages[0],
        "Miete 2025\nDatum\tZweck\tBetrag\tAnteil\n2025-03-01\tMiete März\t1.234,50 €\t25 %\n2025-04-01\tNebenkosten\t-80,00 €\t7"
    );
    assert_eq!(pages[1], "Notizen\nZählerstand\t4711\t0.3");
    let free = read(file!("table.ods")).unwrap().concat();
    assert!(free.contains("Miete März\t"), "{free}");
}

#[test]
fn slides_are_pages() {
    for bytes in [file!("slides.pptx"), file!("slides.odp")] {
        let pages = read(bytes).unwrap();
        assert_eq!(pages.len(), 2, "{pages:?}");
        assert!(pages[0].contains("Vereinsfest am Hafen"));
        assert!(pages[1].contains("Zelt\t350 Euro"), "{pages:?}");
    }
}

#[test]
fn long_texts_lose_nothing_and_broken_files_are_refused() {
    let long = "Wörter ohne Ende ".repeat(4_000);
    let pages = cut(vec![long.clone()]);
    assert!(pages.iter().all(|page| page.len() <= LONGEST));
    assert_eq!(pages.concat(), long.trim_end());
    let locked = b"\xD0\xCF\x11\xE0 rest".to_vec();
    assert_eq!(read(locked), Err(Trouble::Locked));
    let bytes = file!("letter.docx");
    for size in [10, bytes.len() / 2, bytes.len() - 30] {
        assert!(read(bytes[..size].to_vec()).is_err());
    }
}
