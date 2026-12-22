#[derive(Debug, thiserror::Error)]
pub enum PdfError {
    #[error("the file needs a password")]
    PasswordRequired,
    #[error("the password is wrong")]
    WrongPassword,
    #[error("the file breaks a safety limit: {0}")]
    Limit(String),
    #[error("the operation was refused: {0}")]
    Refused(String),
    #[error("the pdf worker failed: {0}")]
    Child(String),
    #[error("the pdf worker took too long")]
    TimedOut,
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

impl From<acloud_sandbox::Error> for PdfError {
    fn from(error: acloud_sandbox::Error) -> Self {
        match error {
            acloud_sandbox::Error::TimedOut => Self::TimedOut,
            acloud_sandbox::Error::Io(error) => Self::Io(error),
        }
    }
}

impl PdfError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::PasswordRequired => "needpassword",
            Self::WrongPassword => "wrongpassword",
            Self::Limit(_) => "limit",
            Self::Refused(_) => "refused",
            Self::Child(_) => "child",
            Self::TimedOut => "timeout",
            Self::Io(_) => "io",
        }
    }

    pub fn from_code(code: &str, message: &str) -> Self {
        match code {
            "needpassword" => Self::PasswordRequired,
            "wrongpassword" => Self::WrongPassword,
            "limit" => Self::Limit(message.to_owned()),
            "refused" => Self::Refused(message.to_owned()),
            _ => Self::Child(format!("{code}: {message}")),
        }
    }
}

pub type Result<T> = std::result::Result<T, PdfError>;
