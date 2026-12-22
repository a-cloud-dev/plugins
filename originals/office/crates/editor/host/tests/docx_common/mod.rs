use acloud_editor::{DocumentEditor, Editor, EditorError, merge_package};
use serde_json::json;
use std::collections::BTreeMap;
use std::io::{Cursor, Read};

pub type Check = Result<(), EditorError>;

pub fn corpus(name: &str) -> Result<Vec<u8>, EditorError> {
    let path = format!(
        "{}/../../office/tests/corpus/docx/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).map_err(|e| EditorError::Open(format!("{name}: {e}")))
}

pub fn parts(bytes: &[u8]) -> Result<BTreeMap<String, String>, EditorError> {
    let bad = |e: String| EditorError::Save(e);
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| bad(e.to_string()))?;
    let mut found = BTreeMap::new();
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).map_err(|e| bad(e.to_string()))?;
        let name = file.name().map_err(|e| bad(e.to_string()))?.into_owned();
        let mut data = Vec::new();
        file.read_to_end(&mut data)
            .map_err(|e| bad(e.to_string()))?;
        found.insert(name, String::from_utf8_lossy(&data).into_owned());
    }
    Ok(found)
}

pub fn caret(editor: &mut DocumentEditor, path: &[usize], off: usize) -> Check {
    editor.run(
        "caret.set",
        json!({"pos": {"story": "body", "path": path, "off": off}}),
    )?;
    Ok(())
}

pub fn saved(
    editor: &mut DocumentEditor,
    original: &[u8],
) -> Result<BTreeMap<String, String>, EditorError> {
    parts(&merge_package(original, &editor.save("docx")?)?)
}

pub fn inner(xml: &str) -> &str {
    xml.find("mc:Ignorable")
        .and_then(|i| xml[i..].find('>').map(|j| &xml[i + j + 1..]))
        .unwrap_or(xml)
}
