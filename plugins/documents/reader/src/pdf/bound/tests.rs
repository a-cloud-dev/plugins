mod drawn;

use hayro_interpret::hayro_syntax::object::Object;

use super::super::{Document, Sight, Trouble};
use super::attached::enclosed;
use super::{Leaf, Losses, bound, losses};

const BOOK: &[u8] = include_bytes!("../../../../tests/sheets/pages/book.pdf");
const SHARED: &[u8] = include_bytes!("../../../../tests/sheets/pages/shared.pdf");
const SIGNED: &[u8] = include_bytes!("../../../../tests/sheets/pages/signed.pdf");
const INVOICE: &[u8] = include_bytes!("../../../../tests/sheets/pages/invoice.pdf");
const PICTURED: &[u8] = include_bytes!("../../../../tests/sheets/pages/pictured.pdf");
const GUARDED: &[u8] = include_bytes!("../../../../tests/sheets/pages/guarded.pdf");
const OLD: &[u8] = include_bytes!("../../../../tests/sheets/pages/locked-rc4.pdf");
const NEW: &[u8] = include_bytes!("../../../../tests/sheets/pages/locked-256.pdf");
const LOCKED: &[u8] = include_bytes!("../../../../tests/sheets/locked.pdf");
const MIXED: &[u8] = include_bytes!("../../../../tests/sheets/mixed.pdf");

fn opened(bytes: &[u8]) -> Document {
    match Document::open(bytes.to_vec()) {
        Ok(document) => document,
        Err(trouble) => panic!("{trouble:?}"),
    }
}

fn leaves(asked: &[(usize, usize, u8)]) -> Vec<Leaf> {
    let leaf = |(source, page, turns): &(usize, usize, u8)| Leaf {
        source: *source,
        page: *page,
        turns: *turns,
    };
    asked.iter().map(leaf).collect()
}

fn whole(sources: &[Document], asked: &[(usize, usize, u8)]) -> Result<Vec<u8>, Trouble> {
    let mut made = Vec::new();
    let shape = bound(sources, &leaves(asked), &mut made)?;
    assert!(shape.fits(made.clone()));
    assert!(!shape.fits(made[..made.len() / 2].to_vec()));
    Ok(made)
}

fn made(sources: &[&[u8]], asked: &[(usize, usize, u8)]) -> Document {
    let sources: Vec<Document> = sources.iter().map(|one| opened(one)).collect();
    match whole(&sources, asked) {
        Ok(bytes) => opened(&bytes),
        Err(trouble) => panic!("{trouble:?}"),
    }
}

fn words(document: &Document) -> Vec<String> {
    let of = |page| match document.look(page) {
        Some(Sight::Text(text) | Sight::Both(text) | Sight::Scan { text, .. }) => text,
        None => String::new(),
    };
    let first = |text: String| text.lines().next().unwrap_or_default().to_owned();
    (0..document.pages()).map(|page| first(of(page))).collect()
}

fn holds(document: &Document, word: &str) -> bool {
    let is_in = |object: Object<'_>| match object {
        Object::Stream(stream) => stream.decoded().is_ok_and(|data| {
            let mut parts = data.windows(word.len());
            parts.any(|part| part == word.as_bytes())
        }),
        object => format!("{object:?}").contains(word),
    };
    document.0.objects().into_iter().any(is_in)
}

#[test]
fn pages_come_in_the_new_order_and_turned() {
    let book = made(&[BOOK], &[(0, 3, 0), (0, 0, 1), (0, 1, 2), (0, 2, 3)]);
    let told = [
        "Seite vier Netzflicker",
        "Seite eins Ankerplatz",
        "Seite zwei Bootssteg",
        "Seite drei Leuchtturm",
    ];

    let sides: Vec<bool> = (0..4)
        .map(|at| {
            let (wide, high) = super::size(&book.0.pages()[at]);
            wide > high
        })
        .collect();

    assert_eq!(sides, [false, true, false, true]);
    assert_eq!(words(&book)[0], told[0]);
    for word in ["Hafenbuch", "Outlines", "Wert0", "Wert2"] {
        assert!(holds(&book, word), "{word}");
    }
    let back = made(&[BOOK], &[(0, 3, 0), (0, 0, 0), (0, 1, 0), (0, 2, 0)]);
    assert_eq!(words(&back), told);
}

#[test]
fn nothing_of_a_page_left_out_stays_in_the_file() {
    let part = made(&[BOOK], &[(0, 0, 0), (0, 3, 0)]);

    assert_eq!(
        words(&part),
        ["Seite eins Ankerplatz", "Seite vier Netzflicker"]
    );
    assert!(holds(&part, "Wert0"));
    for word in ["Leuchtturm", "Bootssteg", "Wert2", "feld2", "Hafenbuch"] {
        assert!(!holds(&part, word), "{word}");
    }
}

#[test]
fn several_files_become_one() {
    let joined = made(&[MIXED, BOOK], &[(0, 1, 0), (1, 2, 0), (0, 0, 0)]);

    assert_eq!(joined.pages(), 3);
    assert_eq!(words(&joined)[1], "Seite drei Leuchtturm");
    assert_eq!(words(&joined)[2], "Stadtwerke Möwenbucht");
    assert!(matches!(joined.look(0), Some(Sight::Scan { .. })));
    assert!(holds(&joined, "Wert2"));
}

#[test]
fn what_a_page_has_from_the_tree_above_it_stays() {
    let one = made(&[SHARED], &[(0, 1, 3)]);
    let (wide, high) = super::size(&one.0.pages()[0]);

    assert!(wide < high);
    assert_eq!(words(&one), ["Seite zwei Bootssteg"]);
}

#[test]
fn a_password_opens_and_the_copy_has_none() {
    for (bytes, pages) in [(OLD, 4), (NEW, 4), (LOCKED, 2)] {
        assert_eq!(Document::open(bytes.to_vec()).err(), Some(Trouble::Locked));
        assert_eq!(
            Document::unlocked(bytes.to_vec(), "falsch").err(),
            Some(Trouble::Locked)
        );
        let Ok(open) = Document::unlocked(bytes.to_vec(), "geheim") else {
            panic!("it stays closed");
        };
        assert!(open.is_guarded());
        let all: Vec<_> = (0..pages).map(|page| (0, page, 0)).collect();
        let Ok(free) = whole(&[open], &all) else {
            panic!("no copy");
        };
        let free = opened(&free);
        assert!(!free.is_guarded());
        assert_eq!(free.pages(), pages);
        assert!(words(&free).iter().all(|text| text.starts_with('S')));
    }
    assert!(opened(GUARDED).is_guarded());
    assert!(!opened(BOOK).is_guarded());
}

#[test]
fn a_signature_is_seen_and_not_carried_on() {
    let signed = opened(SIGNED);
    assert!(signed.is_signed());
    assert!(!opened(BOOK).is_signed());

    let new = made(&[SIGNED], &[(0, 0, 1), (0, 1, 0), (0, 2, 0), (0, 3, 0)]);

    assert!(!new.is_signed());
    assert!(!holds(&new, "PPKLite"));
}

#[test]
fn a_plan_that_does_not_fit_is_refused() {
    let refused = |asked: &[(usize, usize, u8)]| whole(&[opened(BOOK)], asked).err();

    assert_eq!(refused(&[]), Some(Trouble::Damaged));
    assert_eq!(refused(&[(0, 4, 0)]), Some(Trouble::Damaged));
    assert_eq!(refused(&[(1, 0, 0)]), Some(Trouble::Damaged));
    assert_eq!(refused(&[(0, 1, 0), (0, 1, 1)]), Some(Trouble::Damaged));
}

#[test]
fn a_broken_file_never_stops_the_app() {
    for length in (0..BOOK.len()).step_by(211) {
        if let Ok(document) = Document::open(BOOK[..length].to_vec()) {
            let all: Vec<_> = (0..document.pages()).map(|page| (0, page, 1)).collect();
            let _ = bound(&[document], &leaves(&all), &mut Vec::new());
        }
    }
}

#[test]
fn a_link_to_a_page_that_is_gone_leads_nowhere() {
    let links = |document: &Document| {
        let links = document
            .0
            .objects()
            .into_iter()
            .filter_map(Object::into_dict);
        let links = links.filter(|one| one.contains_key("Border"));
        links
            .map(|one| one.contains_key("Dest"))
            .collect::<Vec<bool>>()
    };
    assert_eq!(links(&made(&[BOOK], &[(0, 0, 0), (0, 2, 0)])), [true]);
    assert_eq!(links(&made(&[BOOK], &[(0, 0, 0), (0, 1, 0)])), [false]);
}

#[test]
fn what_is_enclosed_goes_with_the_first_page() {
    for asked in [
        &[(0, 0, 0), (0, 1, 0), (0, 2, 0), (0, 3, 0)][..],
        &[(0, 1, 0), (0, 0, 1)],
    ] {
        let kept = made(&[INVOICE], asked);
        for word in ["Seilerei Ankerplatz", "EmbeddedFiles", "AFRelationship"] {
            assert!(holds(&kept, word), "{word}");
        }
        assert_eq!(holds(&kept, "Lochmass"), asked.len() == 4);
        assert_eq!(enclosed(&kept).len(), 1);
    }
    let without = made(&[INVOICE], &[(0, 1, 0), (0, 3, 0)]);
    assert!(!holds(&without, "Seilerei") && holds(&without, "Lochmass"));
    let joined = made(&[INVOICE, INVOICE], &[(0, 0, 0), (1, 0, 0)]);
    assert_eq!(enclosed(&joined).len(), 2);
}

#[test]
fn what_would_be_lost_is_named() {
    let lost = |asked: &[&[(usize, usize, u8)]]| {
        let results: Vec<Vec<Leaf>> = asked.iter().map(|one| leaves(one)).collect();
        losses(&[opened(INVOICE)], &results)
    };
    let all = [(0, 3, 0), (0, 2, 0), (0, 1, 0), (0, 0, 0)];
    assert_eq!(lost(&[&all]), Losses::default());
    assert_eq!(
        lost(&[&all[..2], &all[2..]]),
        Losses {
            files: Vec::new(),
            has_bookmarks: true
        }
    );
    assert_eq!(lost(&[&all[..1]]).files, ["factur-x.xml"]);
    assert_eq!(lost(&[&all[2..]]).files, ["Maße.txt"]);
}

#[test]
fn a_picture_only_a_removed_page_shows_is_not_in_the_file() {
    let words = [
        "Ankerplatz",
        "Bootssteg",
        "Leuchtturm",
        "Netzflicker",
        "Oelzeug",
    ];
    let held = |asked: &[(usize, usize, u8)]| {
        let part = made(&[PICTURED], asked);
        words.map(|word| holds(&part, word))
    };
    assert_eq!(held(&[(0, 0, 0)]), [true, false, true, false, false]);
    assert_eq!(held(&[(0, 1, 0)]), [false, true, false, false, false]);
    assert_eq!(held(&[(0, 2, 0)]), [false, false, false, true, false]);
    assert_eq!(
        held(&[(0, 2, 0), (0, 1, 0)]),
        [false, true, false, true, false]
    );
    assert_eq!(held(&[(0, 0, 0), (0, 1, 0), (0, 2, 0)]), [true; 5]);
}
