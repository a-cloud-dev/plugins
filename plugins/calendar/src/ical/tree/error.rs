use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    TooManyLines,
    NoColon,
    NoName,
    TooDeep,
    EndWithoutBegin,
    MismatchedEnd,
    OutsideComponent,
    Incomplete,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::TooManyLines => "too many lines",
            Self::NoColon => "a line has no colon",
            Self::NoName => "a line has no name",
            Self::TooDeep => "components are nested too deeply",
            Self::EndWithoutBegin => "END without BEGIN",
            Self::MismatchedEnd => "mismatched END",
            Self::OutsideComponent => "a property outside of a component",
            Self::Incomplete => "not a complete object",
        })
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
