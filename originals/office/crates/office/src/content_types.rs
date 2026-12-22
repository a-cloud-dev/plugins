use crate::error::{OfficeError, Result};
use crate::package::Package;

const NAME: &str = "[Content_Types].xml";

fn insert(package: &mut Package, entry: &str) -> Result<()> {
    let text = package.read_text(NAME)?;
    let at = text
        .rfind("</Types>")
        .ok_or_else(|| OfficeError::Package("content types has no end".into()))?;
    let mut updated = String::with_capacity(text.len() + entry.len());
    updated.push_str(&text[..at]);
    updated.push_str(entry);
    updated.push_str(&text[at..]);
    package.set(NAME, updated.into_bytes())
}

pub fn ensure_default(package: &mut Package, extension: &str, mime: &str) -> Result<()> {
    let text = package.read_text(NAME)?;
    let needle = format!("Extension=\"{extension}\"");
    if text
        .to_ascii_lowercase()
        .contains(&needle.to_ascii_lowercase())
    {
        return Ok(());
    }
    insert(
        package,
        &format!("<Default Extension=\"{extension}\" ContentType=\"{mime}\"/>"),
    )
}

pub fn ensure_override(package: &mut Package, part: &str, mime: &str) -> Result<()> {
    let text = package.read_text(NAME)?;
    if text.contains(&format!("PartName=\"/{part}\"")) {
        return Ok(());
    }
    insert(
        package,
        &format!("<Override PartName=\"/{part}\" ContentType=\"{mime}\"/>"),
    )
}
