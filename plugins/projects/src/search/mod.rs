mod ast;
mod compile;
pub mod filters;
mod lex;
mod parse;
pub mod run;
pub mod subscriptions;
mod values;
pub mod words;

use crate::access::Visible;

pub const MAX_QUERY_CHARS: usize = 2_000;
pub const MAX_TOKENS: usize = 300;
pub const MAX_DEPTH: usize = 16;
pub const MAX_LIST: usize = 100;
pub const MAX_ORDER: usize = 4;
const SHOWN_CHARS: usize = 30;

#[derive(Debug)]
pub struct QueryError {
    english: String,
    german: String,
    position: usize,
    before: String,
}

impl QueryError {
    pub(crate) fn new(
        english: impl Into<String>,
        german: impl Into<String>,
        position: usize,
    ) -> Self {
        Self {
            english: english.into(),
            german: german.into(),
            position,
            before: String::new(),
        }
    }

    fn seen_in(mut self, source: &str) -> Self {
        let before = source.get(..self.position).unwrap_or_default().trim_end();
        let skipped = before.chars().count().saturating_sub(SHOWN_CHARS);
        self.before = before.chars().skip(skipped).collect();
        if skipped > 0 {
            self.before.insert(0, '…');
        }
        self
    }
}

fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

impl From<QueryError> for acloud::Error {
    fn from(error: QueryError) -> Self {
        let (english, german) = (sentence(&error.english), sentence(&error.german));
        if error.before.is_empty() {
            return crate::fail::invalid(&english, &german);
        }
        crate::fail::invalid(
            &format!("{english} after “{}”", error.before),
            &format!("{german} nach „{}“", error.before),
        )
    }
}

pub fn is_ordered(query: &str) -> acloud::Result<bool> {
    Ok(!parse::parse(query)?.order.is_empty())
}

pub fn check(query: &str) -> acloud::Result<()> {
    compile::compile(&parse::parse(query)?, &Visible::load()?)?;
    Ok(())
}

fn order_at(query: &str) -> usize {
    let lower = query.to_ascii_lowercase();
    let mut quoted = false;
    for (at, letter) in lower.char_indices() {
        if letter == '"' {
            quoted = !quoted;
        }
        if !quoted && lower[at..].starts_with("order by") {
            return at;
        }
    }
    query.len()
}

pub fn within(key: &str, query: &str) -> acloud::Result<String> {
    parse::parse(query)?;
    let (filter, order) = query.split_at(order_at(query));
    Ok(match filter.trim() {
        "" => format!("project = {key} {order}"),
        filter => format!("project = {key} AND ({filter}) {order}"),
    })
}

pub fn all_of(parts: &[String]) -> String {
    let filters: Vec<String> = parts
        .iter()
        .map(|part| part.split_at(order_at(part)).0.trim())
        .filter(|filter| !filter.is_empty())
        .map(|filter| format!("({filter})"))
        .collect();
    filters.join(" AND ")
}

pub fn read(typed: &str) -> String {
    let words = typed.trim();
    let is_query = words.contains(['=', '~', '<', '>', '"', '('])
        || order_at(words) < words.len()
        || parse::parse(words).is_ok_and(|query| query.own.is_empty());
    if words.is_empty() || is_query {
        return words.to_owned();
    }
    format!("text ~ \"{}\"", words.replace('\\', "\\\\"))
}
