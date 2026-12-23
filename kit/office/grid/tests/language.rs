use gridcraft_engine::core::Value;
use gridcraft_engine::model::Workbook;
use office_grid::language::Language::{English, German};

#[test]
fn formulas_change_language_and_come_back() {
    let pairs = [
        ("=SUM(A1:B2,1.5)", "=SUMME(A1:B2;1,5)"),
        (
            "=IF(A1>0,\"a,b;SUM(\",FALSE)",
            "=WENN(A1>0;\"a,b;SUM(\";FALSCH)",
        ),
        ("=SUM({1.5,2;3,4})", "=SUMME({1,5.2;3.4})"),
        ("='A,B''s'!A1+Sheet1!$B$2", "='A,B''s'!A1+Sheet1!$B$2"),
        (
            "=IFERROR(VLOOKUP(#N/A,T[[#Totals],[a,b]],2),.5)",
            "=WENNFEHLER(SVERWEIS(#NV;T[[#Ergebnisse],[a,b]];2);,5)",
        ),
        ("=STDEV.S(A1:A3)*1.5E+3", "=STABW.S(A1:A3)*1,5E+3"),
        ("=T.DIST.2T(1,2)&TRUE", "=T.VERT.2S(1;2)&WAHR"),
        ("=\"\"&\"x\"\"y\"", "=\"\"&\"x\"\"y\""),
    ];
    for (english, german) in pairs {
        assert_eq!(German.formula_out(english), german);
        assert_eq!(German.formula_in(german), english);
        assert_eq!(English.formula_in(english), english);
    }
}

#[test]
fn every_function_name_has_one_translation() {
    for function in gridcraft_engine::functions::all() {
        let english = format!("={}(A1)", function.name);
        let german = German.formula_out(&english);
        assert_eq!(German.formula_in(&german), english);
    }
}

#[test]
fn typed_values_are_read_the_german_way() {
    let pairs = [
        ("1,5", "1.5"),
        ("1.234,5", "1,234.5"),
        ("-1.234.567", "-1,234,567"),
        ("12,5 %", "12.5%"),
        ("1,5E3", "1.5E3"),
        ("23.12.2026", "12/23/2026"),
        ("23.12.26 10:30", "12/23/2026 10:30"),
        ("1.5", "1-May"),
        ("1/2", "1-Feb"),
        ("31/12/2026", "12/31/2026"),
        ("1-2-26", "2/1/2026"),
        ("2026-12-31", "2026-12-31"),
        ("3 1/2", "3 1/2"),
        ("-5", "-5"),
        ("3. März 2027", "3-Mar-2027"),
        ("wahr", "TRUE"),
        ("#NV", "#N/A"),
        ("Hallo, Welt", "Hallo, Welt"),
        ("1.2.3.4", "1.2.3.4"),
        ("32.13.2026", "32.13.2026"),
        ("'1,5", "'1,5"),
        ("+A1*1,5", "+A1*1.5"),
        (",", ","),
        ("-", "-"),
        ("", ""),
    ];
    for (german, english) in pairs {
        assert_eq!(German.typed(german), english, "{german}");
    }
}

#[test]
fn a_value_is_edited_as_it_is_typed() {
    for text in [
        "1,5",
        "-3",
        "12,5%",
        "23.12.2026",
        "WAHR",
        "#BEZUG!",
        "=SUMME(A1;2,5)",
        "Text, mit Komma.",
    ] {
        assert_eq!(German.edited(&German.typed(text)), text);
    }
}

#[test]
fn values_are_shown_the_german_way() {
    let workbook = Workbook::new();
    let shown = |value: f64, code: &str| German.shown(&Value::Number(value), code, &workbook).text;
    assert_eq!(shown(1234.5, "#,##0.00"), "1.234,50");
    assert_eq!(shown(1234.5, "#,##0.00 \"€\""), "1.234,50 €");
    assert_eq!(shown(46379.0, "m/d/yyyy"), "23.12.2026");
    assert_eq!(
        shown(46379.0, "dddd, mmmm d, yyyy"),
        "Mittwoch, 23. Dezember 2026"
    );
    assert_eq!(shown(46379.0, "mmm yy"), "Dez 26");
    assert_eq!(
        German.shown(&Value::Bool(true), "General", &workbook).text,
        "WAHR"
    );
    assert_eq!(
        English
            .shown(&Value::Number(1234.5), "#,##0.00", &workbook)
            .text,
        "1,234.50"
    );
}

#[test]
fn money_brings_its_format() {
    assert_eq!(
        German.currency("1.250,50 €"),
        Some(("1,250.50".into(), "#,##0.00 \"€\""))
    );
    assert_eq!(English.currency("€12"), Some(("12".into(), "\"€\"#,##0")));
    assert_eq!(German.currency("viel €"), None);
}
