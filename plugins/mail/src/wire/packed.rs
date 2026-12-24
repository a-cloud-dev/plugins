use acloud::serde::{Deserialize, Deserializer, Serializer, de};

use super::raw_of;
use crate::letter::base64;

pub fn serialize<S: Serializer>(bytes: &[u8], to: S) -> Result<S::Ok, S::Error> {
    to.serialize_str(&text_of(bytes))
}

pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<u8>, D::Error> {
    let text = String::deserialize(from)?;
    raw_of(&text).ok_or_else(|| de::Error::custom("broken bytes"))
}

pub fn text_of(bytes: &[u8]) -> String {
    let mut out = Vec::with_capacity(bytes.len() / 3 * 4 + 4);
    base64(bytes, &mut out);
    String::from_utf8(out).unwrap_or_default()
}
