use acloud::{Error, ErrorKind};

#[derive(Debug)]
pub enum Fault {
    NotFound,
    Denied(&'static str),
    Changed,
    Exists,
    UidTaken(String),
    Full,
    TooLarge,
    Invalid(String),
    Platform(Error),
}

pub type Outcome<T> = Result<T, Fault>;

impl From<Error> for Fault {
    fn from(error: Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::Denied => Self::Denied("not allowed"),
            ErrorKind::Invalid => Self::Invalid(error.message().to_owned()),
            _ => Self::Platform(error),
        }
    }
}

impl From<Fault> for Error {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::NotFound => Self::not_found(),
            Fault::Denied(_) => Self::denied(),
            Fault::Changed => Self::conflict("changed"),
            Fault::Exists => Self::conflict("already exists"),
            Fault::UidTaken(uid) => Self::conflict(format!("{uid} already exists")),
            Fault::Full => Self::new(ErrorKind::Limit, "there is no more room"),
            Fault::TooLarge => Self::new(ErrorKind::Limit, "an event is at most 1 MiB"),
            Fault::Invalid(reason) => Self::invalid(reason),
            Fault::Platform(error) => error,
        }
    }
}
