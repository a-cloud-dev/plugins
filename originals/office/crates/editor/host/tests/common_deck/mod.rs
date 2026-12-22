use acloud_editor::{Editor, EditorError, PresentationEditor};
use deckcraft_engine::Session;
use deckcraft_engine::cmd::file::save_bytes;
use serde_json::{Value, json};

fn fail(e: impl std::fmt::Display) -> EditorError {
    EditorError::Command(e.to_string())
}

pub fn deck() -> Result<Vec<u8>, EditorError> {
    let mut session = Session::with_new();
    for (title, body) in [("First", "alpha"), ("Second", "beta"), ("Third", "gamma")] {
        session
            .execute(
                "slide.new",
                &json!({"layout": "titleAndContent", "title": title, "body": body}),
            )
            .map_err(fail)?;
    }
    let state = session.doc().map_err(fail)?;
    save_bytes(&state.doc, "pptx").map_err(fail)
}

pub fn editor() -> Result<PresentationEditor, EditorError> {
    PresentationEditor::open("deck.pptx", &deck()?)
}

pub fn texts(editor: &mut PresentationEditor, slide: usize) -> Result<Vec<String>, EditorError> {
    let view = editor.view(&json!({"slide": slide}))?;
    Ok(view["shapes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["text"].as_str().unwrap_or_default().to_string())
        .collect())
}

pub fn slide_count(editor: &mut PresentationEditor) -> Result<usize, EditorError> {
    let view: Value = editor.view(&json!({}))?;
    Ok(view["slides"].as_array().map_or(0, Vec::len))
}
