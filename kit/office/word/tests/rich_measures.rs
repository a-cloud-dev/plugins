use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");

fn rich(editor: &Editor) -> Result<String, Box<dyn std::error::Error>> {
    Ok(String::from_utf8(editor.save("a.rtf")?)?)
}

fn again(text: &str) -> Result<Editor, String> {
    Editor::open("a.rtf", text.as_bytes(), None)
}

fn written(steps: &[(&str, Value)]) -> Result<Editor, Box<dyn std::error::Error>> {
    let mut editor = Editor::open("a.txt", b"Preis\t12,50", None)?;
    for (id, params) in steps {
        editor.run(id, params)?;
    }
    Ok(editor)
}

#[test]
fn a_paragraph_keeps_its_measures_in_the_rich_text() -> Outcome {
    let editor = written(&[
        (
            "para.indents",
            json!({ "left": 36, "right": 18, "firstLine": -18 }),
        ),
        ("para.spacing", json!({ "before": 6, "after": 12 })),
        ("para.lineSpacing", json!({ "value": 1.5 })),
    ])?;
    let text = rich(&editor)?;
    assert!(text.contains("\\sb120\\sa240\\sl360\\slmult1\\li720\\ri360\\fi-360"));
    let back = rich(&again(&text)?)?;
    assert!(back.contains("\\sb120\\sa240\\sl360\\slmult1\\li720\\ri360\\fi-360"));
    Ok(())
}

#[test]
fn what_a_style_gives_goes_into_the_rich_text_and_comes_back() -> Outcome {
    let text = rich(&Editor::open("a.docx", REPORT, None)?)?;
    let back = rich(&again(&text)?)?;
    for found in [&text, &back] {
        assert_eq!(found.matches("\\sb280\\sa80\\sl276").count(), 4);
        assert_eq!(found.matches("{\\b\\f1\\fs26\\cf1 ").count(), 4);
        assert!(!found.contains("7f3a"));
    }
    Ok(())
}

#[test]
fn tabs_shading_and_what_stays_together_are_read() -> Outcome {
    let text = "{\\rtf1\\ansi{\\colortbl;\\red1\\green2\\blue3;\\red250\\green240\\blue200;}\
        {\\stylesheet{\\s0 Normal;}{\\s1\\b\\fs32 heading 1;}}\\binfsxn4\
        \\pard\\plain\\tqr\\tldot\\tx9000\\keepn\\keep\\cbpat2 Preis\\tab 12,50\\par\
        \\pard\\plain Danach\\par{\\pard\\tx400 a\\par}\\pard b\\par\
        \\pard\\plain\\s1\\b\\fs32 Fett {\\b0 mager}\\par}";
    let found = rich(&again(text)?)?;
    let lines: Vec<&str> = found
        .lines()
        .filter(|line| line.starts_with("\\pard"))
        .collect();
    let line = |word: &str| lines.iter().find(|line| line.contains(word)).copied();
    let first = line("Preis").ok_or("Preis")?;
    assert!(first.contains("\\tqr\\tldot\\tx9000") && first.contains("\\keepn\\keep"));
    assert!(first.contains("\\cbpat") && found.contains("\\red250\\green240\\blue200;"));
    let next = line("Danach").ok_or("Danach")?;
    assert!(!next.contains("\\tx") && !next.contains("\\cbpat"));
    assert!(line(" a").is_some_and(|line| line.contains("\\tx400")));
    let bold = line("Fett").ok_or("Fett")?;
    assert!(bold.contains("{\\b") && !bold.contains("\\b mager"));
    assert!(!found.contains("7f3a"));
    Ok(())
}

#[test]
fn looks_of_letters_go_into_the_rich_text_and_come_back() -> Outcome {
    for (id, params, words) in [
        ("format.smallCaps", json!({}), "\\scaps1 "),
        ("format.allCaps", json!({}), "\\caps1 "),
        ("format.hidden", json!({}), "\\v1 "),
        ("format.doubleUnderline", json!({}), "\\uldb1 "),
        ("format.doubleStrikethrough", json!({}), "\\striked1 "),
        ("format.spacing", json!({ "points": 2 }), "\\expndtw40 "),
    ] {
        let select = ("select.all", json!({}));
        let editor = written(&[select, (id, params)])?;
        let text = rich(&editor)?;
        assert!(text.contains(&format!("{words}Preis")), "{id}: {text}");
        let back = rich(&again(&text)?)?;
        assert!(back.contains(&format!("{words}Preis")), "{id}: {back}");
        assert!(!back.contains("7f3a"));
    }
    Ok(())
}

#[test]
fn looks_of_a_foreign_rich_text_end_where_they_end() -> Outcome {
    let text = "{\\rtf1\\ansi{\\header\\pard{\\scaps Kopf}\\par}\
        \\pard Offen {\\v geheim \\'fc} weit{\\expndtw20 er} {\\caps gro\\u223?\\caps0  klein}\\par\
        {\\field{\\*\\fldinst PAGE}{\\fldrslt{\\scaps 1}}}\\par}";
    let found = rich(&again(text)?)?;
    assert!(found.contains("\\v1 geheim \\u252?\\v0 "), "{found}");
    assert!(found.contains("\\expndtw20 er\\expndtw0 "));
    assert!(found.contains("\\caps1 gro\\u223?\\caps0 "));
    assert!(found.contains("\\scaps1 Kopf\\scaps0 "));
    assert!(!found.contains("7f3a"));
    Ok(())
}

fn words(editor: &Editor) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let text = String::from_utf8(editor.save("a.txt")?)?;
    Ok(text.split_whitespace().map(str::to_owned).collect())
}

#[test]
fn every_sample_goes_through_the_rich_text_without_losing_a_word() -> Outcome {
    let mut seen = 0;
    for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../samples/word"))? {
        let path = file?.path();
        if path.extension().is_none_or(|ending| ending != "docx") {
            continue;
        }
        let Ok(editor) = Editor::open("a.docx", &std::fs::read(&path)?, None) else {
            continue;
        };
        let text = rich(&editor)?;
        let back = again(&text)?;
        assert_eq!(words(&back)?, words(&editor)?, "{path:?}");
        assert!(!text.contains("7f3a") && !rich(&back)?.contains("7f3a"));
        seen += 1;
    }
    assert!(seen > 5);
    Ok(())
}
