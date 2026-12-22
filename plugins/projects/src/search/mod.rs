mod ast;
mod compile;
pub mod filters;
mod lex;
mod parse;
pub mod run;
mod values;

pub const MAX_QUERY_CHARS: usize = 2_000;
pub const MAX_TOKENS: usize = 300;
pub const MAX_DEPTH: usize = 16;
pub const MAX_LIST: usize = 100;
pub const MAX_ORDER: usize = 4;

#[derive(Debug)]
pub struct QueryError {
    english: String,
    german: String,
    position: usize,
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
        }
    }
}

impl From<QueryError> for acloud::Error {
    fn from(error: QueryError) -> Self {
        crate::fail::invalid(
            &format!("{} (at {})", error.english, error.position),
            &format!("{} (bei {})", error.german, error.position),
        )
    }
}

pub fn check(query: &str) -> acloud::Result<()> {
    compile::compile(&parse::parse(query)?)?;
    Ok(())
}
