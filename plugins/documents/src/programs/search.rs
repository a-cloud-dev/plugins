use acloud::prelude::*;
use acloud::serde_json::json;

use super::answer;
use super::asked::Asked;
use crate::folded::folded;
use crate::search::written;

pub fn words(person: &str, query: &str) -> Result<Response> {
    let asked = Asked::of(query);
    let term = folded(asked.get("term").unwrap_or_default().trim());
    let many = asked.number("limit").unwrap_or(10).clamp(1, 50) as usize;
    let words = written(person, &term)?.into_iter().take(many);
    let words: Vec<String> = words.map(|word| folded(&word)).collect();
    Ok(answer(200, &json!(words)))
}
