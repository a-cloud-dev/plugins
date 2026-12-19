mod ast;
mod compile;
mod fields;
mod lex;
mod parse;

pub use ast::{Expr, Field, Func, Op, Order, Query, Value};
pub use compile::{Context, order_by, write_where};
pub use parse::parse;

pub const MAX_QUERY_CHARS: usize = 2_000;
pub const MAX_TOKENS: usize = 300;
pub const MAX_DEPTH: usize = 16;
pub const MAX_LIST: usize = 100;
pub const MAX_ORDER: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryError {
    pub message: String,
    pub position: usize,
}

impl QueryError {
    pub(crate) fn new(message: impl Into<String>, position: usize) -> Self {
        Self {
            message: message.into(),
            position,
        }
    }
}

impl From<QueryError> for crate::Error {
    fn from(error: QueryError) -> Self {
        Self::invalid(
            "query",
            format!("{} (at {})", error.message, error.position),
        )
    }
}
