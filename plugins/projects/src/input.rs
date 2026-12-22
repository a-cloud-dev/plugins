use acloud::Result;
use acloud::serde::{Deserialize, Deserializer};

use crate::fail;

pub fn name(text: &str, longest: usize) -> Result<String> {
    let text = text.trim().replace(['\n', '\r'], " ");
    if text.is_empty() || text.chars().count() > longest {
        return Err(fail::invalid(
            &format!("Use 1 to {longest} characters."),
            &format!("Bitte 1 bis {longest} Zeichen verwenden."),
        ));
    }
    Ok(text)
}

pub fn short(text: &str, longest: usize) -> Result<String> {
    if text.chars().count() > longest {
        return Err(fail::invalid(
            &format!("Use at most {longest} characters."),
            &format!("Bitte höchstens {longest} Zeichen verwenden."),
        ));
    }
    Ok(text.to_owned())
}

pub fn color(text: &str) -> Result<String> {
    let digits = text.strip_prefix('#').unwrap_or_default();
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(fail::invalid(
            "Use a color like #1a73e8.",
            "Bitte eine Farbe wie #1a73e8 verwenden.",
        ));
    }
    Ok(text.to_ascii_lowercase())
}

pub fn nullable<'de, D, T>(deserializer: D) -> std::result::Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

pub fn contains(text: &str, part: &str) -> bool {
    text.to_lowercase().contains(&part.to_lowercase())
}
