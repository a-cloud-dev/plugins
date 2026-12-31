use serde::{Deserialize, Deserializer};

const FIRST: i64 = -30_610_224_000;
const LAST: i64 = 253_370_764_800;

pub fn nearest<'de, D: Deserializer<'de>>(asked: D) -> Result<Option<i64>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Asked {
        Number(i64),
        Text(String),
    }
    Ok(match Option::<Asked>::deserialize(asked)? {
        Some(Asked::Number(at)) => Some(at.clamp(FIRST, LAST)),
        Some(Asked::Text(text)) => read(&text),
        None => None,
    })
}

fn read(text: &str) -> Option<i64> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|one| one.is_ascii_digit()) {
        return None;
    }
    let beyond = if digits.len() < text.len() {
        FIRST
    } else {
        LAST
    };
    Some(text.parse().unwrap_or(beyond).clamp(FIRST, LAST))
}
