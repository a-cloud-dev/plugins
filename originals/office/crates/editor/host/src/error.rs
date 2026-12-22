use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorError {
    Open(String),
    Refused(String),
    Command(String),
    Query(String),
    Save(String),
    Unsupported(String),
}

impl fmt::Display for EditorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(m)
            | Self::Refused(m)
            | Self::Command(m)
            | Self::Query(m)
            | Self::Save(m)
            | Self::Unsupported(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for EditorError {}
