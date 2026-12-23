use office_grid::Editor;
use serde_json::json;

type Outcome = Result<(), String>;

fn opened(name: &str, bytes: &[u8]) -> Result<Editor, String> {
    let mut editor = Editor::open(name, bytes, None)?;
    editor.speak("de");
    Ok(editor)
}

fn typed(editor: &mut Editor, cell: &str, text: &str) -> Outcome {
    editor.run("edit.goTo", &json!({ "reference": cell }))?;
    editor.run("surface.enter", &json!({ "text": text, "then": "stay" }))?;
    Ok(())
}

fn shown(editor: &mut Editor, cell: &str) -> Result<String, String> {
    editor.run("edit.goTo", &json!({ "reference": cell }))?;
    Ok(editor.view()["cell"]["shown"]
        .as_str()
        .unwrap_or_default()
        .to_string())
}

fn read(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

const GERMAN: &str = "Name;Betrag;Klein;Tag;PLZ;Telefon;Lang;Anteil;Euro;Fassung;Ja\r\n\
    Müller;1.234,56;1.234;31.12.2026;01067;+4917012345;12345678901234567890;12,5 %;900,50 €;1.10;WAHR\r\n";

#[test]
fn what_nobody_touched_stays_sign_by_sign() -> Outcome {
    let files = [
        GERMAN,
        "Name,Amount,Small,Day,Zip,Version\r\nAda,\"1,234.56\",3.14,2026-12-31,01067,1.10\r\n",
        "Name;Preis\nBoot;3.14\nSegel;2.50",
        "sep=;\r\na;1,50\r\n",
        "sep=|\r\na|1,50\r\n",
        "a,b;1,5\r\n",
        "\u{feff}Ort;Zahl\r\nKöln;0,10\r\n",
        "a;b;c\r\n1;;\r\n;;\r\n;;3\r\n",
    ];
    for file in files {
        assert_eq!(
            read(&opened("a.csv", file.as_bytes())?.save("a.csv")?),
            file
        );
    }
    let tabs = "Ort\tZahl\r\nKöln\t0,10\r\n";
    assert_eq!(
        read(&opened("a.tsv", tabs.as_bytes())?.save("a.tsv")?),
        tabs
    );
    Ok(())
}

#[test]
fn a_german_file_is_calculated_and_changed_the_german_way() -> Outcome {
    let mut editor = opened("a.csv", GERMAN.as_bytes())?;
    typed(&mut editor, "L2", "=B2+C2")?;
    assert_eq!(shown(&mut editor, "L2")?, "2468,56");
    assert_eq!(shown(&mut editor, "D2")?, "31.12.2026");
    assert_eq!(shown(&mut editor, "E2")?, "01067");
    typed(&mut editor, "C2", "2,5")?;
    let saved = read(&editor.save("a.csv")?);
    let line = saved.lines().nth(1).unwrap_or_default();
    assert_eq!(
        line,
        "Müller;1.234,56;2,5;31.12.2026;01067;+4917012345;12345678901234567890;12,5 %;900,50 €;1.10;WAHR;1237,06"
    );
    Ok(())
}

#[test]
fn a_new_row_moves_the_fields_and_keeps_them() -> Outcome {
    let mut editor = opened("a.csv", GERMAN.as_bytes())?;
    editor.run("edit.goTo", &json!({ "reference": "A2" }))?;
    editor.run("home.insertRows", &json!({}))?;
    let saved = read(&editor.save("a.csv")?);
    assert_eq!(saved.lines().nth(2), GERMAN.lines().nth(1));
    Ok(())
}

#[test]
fn the_signs_of_an_old_file_stay_in_its_own_code() -> Outcome {
    let old = b"M\xfcller;1,50;\x80\r\n";
    assert_eq!(opened("a.csv", old)?.save("a.csv")?, old);
    let mut editor = opened("a.csv", old)?;
    typed(&mut editor, "A1", "Łódź")?;
    let saved = editor.save("a.csv")?;
    assert!(saved.starts_with(&[0xef, 0xbb, 0xbf]));
    assert!(read(&saved).contains("Łódź;1,50;€"));
    Ok(())
}

#[test]
fn an_export_is_read_by_the_program_of_the_reader() -> Outcome {
    let budget = include_bytes!("../../../../plugins/office/templates/budget-de.xlsx");
    let mut editor = opened("budget-de.xlsx", budget)?;
    let german = read(&editor.save("file.csv")?);
    assert!(german.starts_with("\u{feff}Monatsbudget;"));
    assert!(german.contains("Miete;900,00;900,00;0,00"), "{german}");
    editor.speak("en");
    assert!(read(&editor.save("file.csv")?).contains("Miete,900.00,900.00,0.00"));
    Ok(())
}

#[test]
fn another_sheet_never_takes_the_place_of_the_file() -> Outcome {
    let mut editor = opened("a.csv", b"a;1\r\n")?;
    editor.run("home.insertSheet", &json!({}))?;
    typed(&mut editor, "A1", "other")?;
    assert_eq!(read(&editor.save("a.csv")?), "a;1\r\n");
    Ok(())
}

#[test]
fn a_german_text_is_brought_in_with_its_numbers() -> Outcome {
    let budget = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
    let mut editor = opened("blank-de.xlsx", budget)?;
    let text = "Ort;Zahl;Tag\r\nKöln;1.234,5;31.12.2026\r\nBonn;0,5;1.1.2027\r\n";
    editor.run(
        "data.fromTextCsv",
        &json!({ "text": text, "sheet": "Orte" }),
    )?;
    typed(&mut editor, "E1", "=B2+B3")?;
    assert_eq!(shown(&mut editor, "E1")?, "1235");
    assert_eq!(shown(&mut editor, "C3")?, "01.01.2027");
    Ok(())
}

#[test]
fn a_long_file_opens_and_is_kept_quickly() -> Outcome {
    let line = "Köln;1.234,56;31.12.2026;01067;1.10\r\n";
    let long = line.repeat(20_000);
    let started = std::time::Instant::now();
    let editor = opened("a.csv", long.as_bytes())?;
    let saved = editor.save("a.csv")?;
    assert!(saved == long.as_bytes());
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
    Ok(())
}

#[test]
fn a_column_of_numbers_that_are_names_stays_text_as_a_whole() -> Outcome {
    let file = b"Ort;PLZ;Menge\r\nDresden;01067;7\r\nK\xc3\xb6ln;50667;8\r\n";
    let mut editor = opened("a.csv", file)?;
    typed(&mut editor, "D1", "=ISTTEXT(B3)")?;
    typed(&mut editor, "D2", "=C2+C3")?;
    assert_eq!(shown(&mut editor, "D1")?, "WAHR");
    assert_eq!(shown(&mut editor, "D2")?, "15");
    Ok(())
}
