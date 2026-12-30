use crate::asking::Asked;
use crate::days::{DAY, from_civil};

fn asked(words: &str) -> Asked {
    Asked::of(words, from_civil(2026, 12, 30), |word| word == "may")
}

fn span(words: &str) -> (i64, i64) {
    let asked = asked(words);
    assert!(asked.terms.is_empty(), "{words}: {asked:?}");
    (asked.from / DAY, asked.to / DAY)
}

fn texts(words: &str) -> Vec<String> {
    let terms = asked(words).terms.into_iter();
    terms.map(|term| term.text).collect()
}

#[test]
fn times_are_understood_in_german_and_english() {
    let august = (from_civil(2025, 8, 1), from_civil(2025, 9, 1));
    for words in ["August 2025", "in Aug. 2025", "2025-08", "im august 2025"] {
        assert_eq!(span(words), august, "{words}");
    }
    let day = (from_civil(2025, 3, 12), from_civil(2025, 3, 13));
    for words in ["12.3.2025", "2025-03-12", "12. März 2025", "12 march 2025"] {
        assert_eq!(span(words), day, "{words}");
    }
    let summer = (from_civil(2022, 6, 1), from_civil(2022, 9, 1));
    assert_eq!(span("Sommer 2022"), summer);
    assert_eq!(span("summer 2022"), summer);
    let winter = (from_civil(2022, 12, 1), from_civil(2023, 3, 1));
    assert_eq!(span("Winter 2022"), winter);
    let year = (from_civil(2024, 1, 1), from_civil(2025, 1, 1));
    assert_eq!(span("2024"), year);
    let today = from_civil(2026, 12, 30);
    assert_eq!(span("gestern"), (today - 1, today));
}

#[test]
fn a_day_without_its_year_is_the_last_one() {
    let day = from_civil(2026, 12, 24);
    assert_eq!(span("24. Dezember"), (day, day + 1));
    let day = from_civil(2025, 12, 31);
    assert_eq!(span("31 dec"), (day, day + 1));
}

#[test]
fn a_month_or_season_alone_is_that_of_every_year() {
    assert_eq!(asked("Juli").months, [7]);
    assert_eq!(asked("winter").months, [12, 1, 2]);
}

#[test]
fn a_name_that_is_also_a_month_stays_a_name() {
    assert_eq!(texts("May"), ["may"]);
    assert_eq!(asked("May").months, Vec::<i64>::new());
    assert!(texts("May 2025").is_empty());
}

#[test]
fn what_is_no_time_and_no_kind_is_looked_for_as_it_is() {
    assert_eq!(texts("Anna und Ben in München"), ["anna", "ben", "munchen"]);
    assert_eq!(texts("31.2.2025"), ["31.2.2025"]);
    assert_eq!(texts("IMG_2022"), ["img_2022"]);
    let found = asked("Videos mit Anna 2024");
    assert!(found.videos && !found.pictures);
    assert_eq!(found.terms.len(), 1);
    assert!(asked("Favoriten").favourites);
}

#[test]
fn times_that_exclude_each_other_find_nothing() {
    let asked = asked("2024 2025");
    assert!(asked.from >= asked.to);
}
