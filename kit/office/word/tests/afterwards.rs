use office_word::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");
const NAME: &str = "a.docx";

fn cite(editor: &mut Editor, tag: &str) -> Outcome {
    let source =
        json!({ "tag": tag, "kind": "book", "author": "Berg, Anna", "title": tag, "year": "2020" });
    editor.run("references.citation", &json!({ "source": source }))?;
    Ok(())
}

fn written(editor: &mut Editor) -> Outcome<Value> {
    editor.run("references.bibliography", &json!({ "title": "Lit" }))?;
    editor.run("select.all", &json!({}))?;
    Ok(editor.copied()["text"].take())
}

#[test]
fn citations_go_on_in_the_chosen_style_after_opening_again() -> Outcome {
    let begun = |style: Option<&str>| -> Outcome<Editor> {
        let mut editor = Editor::open(NAME, BLANK, None)?;
        cite(&mut editor, "Hafen")?;
        if let Some(style) = style {
            editor.run("references.citationStyle", &json!({ "style": style }))?;
        }
        Ok(editor)
    };
    let mut again = Editor::open(NAME, &begun(Some("mla"))?.save(NAME)?, None)?;
    let mut usual = begun(None)?;
    let mut straight = begun(Some("mla"))?;
    for editor in [&mut again, &mut usual, &mut straight] {
        editor.run("caret.docEnd", &json!({}))?;
        cite(editor, "Stadt")?;
    }
    let again = written(&mut again)?;
    assert!(
        again.as_str().is_some_and(|text| text.contains("Stadt")),
        "{again}"
    );
    assert_eq!(again, written(&mut straight)?);
    assert_ne!(again, written(&mut usual)?);
    Ok(())
}
