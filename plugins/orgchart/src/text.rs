use crate::language::refuse;
use acloud::prelude::*;

pub const NAME: usize = 100;
pub const LINE: usize = 120;
pub const PHONE: usize = 50;

pub fn clean(text: &str) -> String {
    let words: Vec<&str> = text
        .split(|sign: char| sign.is_whitespace() || sign.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    words.join(" ")
}

pub fn cut(text: &str, most: usize) -> String {
    clean(text).chars().take(most).collect()
}

pub fn line(text: &str, most: usize) -> Result<String> {
    let text = clean(text);
    if text.chars().count() > most {
        return Err(refuse(
            "One of the entries is too long",
            "Eine der Angaben ist zu lang",
        ));
    }
    Ok(text)
}

pub fn key(text: &str) -> String {
    clean(text).to_lowercase()
}
