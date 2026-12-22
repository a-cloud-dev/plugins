#[derive(Debug, thiserror::Error)]
pub enum OfficeError {
    #[error("the file is not a valid package: {0}")]
    Package(String),
    #[error("the file breaks a safety limit: {0}")]
    Limit(String),
    #[error("the file contains unsafe content: {0}")]
    Unsafe(String),
    #[error("the xml is not valid: {0}")]
    Xml(String),
    #[error("the file has no {0}")]
    Missing(String),
    #[error("the model cannot be saved: {0}")]
    Model(String),
    #[error("the converter failed: {0}")]
    Child(String),
    #[error("the converter took too long")]
    TimedOut,
    #[error("too many conversions at once")]
    Busy,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

impl From<acloud_sandbox::Error> for OfficeError {
    fn from(error: acloud_sandbox::Error) -> Self {
        match error {
            acloud_sandbox::Error::TimedOut => Self::TimedOut,
            acloud_sandbox::Error::Io(error) => Self::Io(error),
        }
    }
}

pub type Result<T> = std::result::Result<T, OfficeError>;

impl OfficeError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Package(_) => "package",
            Self::Limit(_) => "limit",
            Self::Unsafe(_) => "unsafe",
            Self::Xml(_) => "xml",
            Self::Missing(_) => "missing",
            Self::Model(_) => "model",
            Self::Child(_) => "child",
            Self::TimedOut => "timeout",
            Self::Busy => "busy",
            Self::Io(_) => "io",
        }
    }

    pub fn from_code(code: &str, message: &str) -> Self {
        let text = message.to_owned();
        match code {
            "package" => Self::Package(text),
            "limit" => Self::Limit(text),
            "unsafe" => Self::Unsafe(text),
            "xml" => Self::Xml(text),
            "missing" => Self::Missing(text),
            "model" => Self::Model(text),
            _ => Self::Child(text),
        }
    }
}
