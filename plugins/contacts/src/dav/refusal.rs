use acloud::http::Response;
use acloud::{Error, ErrorKind};

use super::XML;
use super::xml::write::text_element;
use crate::shelf::{Fault, LARGEST_CARD};

pub const METHODS: &str =
    "OPTIONS, GET, HEAD, DELETE, PROPFIND, PUT, PROPPATCH, COPY, MOVE, REPORT, MKCOL";

#[derive(Debug)]
pub struct Refusal {
    status: u16,
    exception: &'static str,
    message: String,
    condition: &'static str,
}

pub type Answer<T> = Result<T, Refusal>;

impl Refusal {
    fn new(status: u16, exception: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            exception,
            message: message.into(),
            condition: "",
        }
    }

    pub fn naming(self, condition: &'static str) -> Self {
        Self { condition, ..self }
    }

    pub fn unknown_token() -> Self {
        Self::forbidden("The sync token is not valid").naming("<d:valid-sync-token/>")
    }

    pub fn not_found() -> Self {
        Self::new(404, "NotFound", "File not found")
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(403, "Forbidden", message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(409, "Conflict", message)
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, "BadRequest", message)
    }

    pub fn precondition(message: impl Into<String>) -> Self {
        Self::new(412, "PreconditionFailed", message)
    }

    pub fn not_implemented(message: impl Into<String>) -> Self {
        Self::new(501, "NotImplemented", message)
    }

    pub fn too_large(limit: usize) -> Self {
        let message = format!("The request body is larger than {} KiB", limit / 1024);
        Self::new(413, "PayloadTooLarge", message)
    }

    pub fn not_allowed(message: impl Into<String>) -> Self {
        Self::new(405, "MethodNotAllowed", message)
    }

    pub fn endless_depth() -> Self {
        Self::forbidden("Depth infinity not supported").naming("<d:propfind-finite-depth/>")
    }

    pub fn into_response(self) -> Response {
        let mut body = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<d:error xmlns:d=\"DAV:\" xmlns:s=\"http://sabredav.org/ns\" xmlns:card=\"urn:ietf:params:xml:ns:carddav\">",
        );
        let exception = format!("Sabre\\DAV\\Exception\\{}", self.exception);
        text_element(&mut body, "s:exception", &exception);
        text_element(&mut body, "s:message", &self.message);
        body.push_str(self.condition);
        body.push_str("</d:error>\n");
        let mut response = Response::new(self.status, XML, body);
        let extra = match self.status {
            405 => Some(("allow", METHODS)),
            429 | 503 => Some(("retry-after", "60")),
            _ => None,
        };
        let extra = extra.map(|(name, value)| (name.to_owned(), value.to_owned()));
        response.headers.extend(extra);
        response
    }
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::not_found(),
            ErrorKind::Denied => Self::forbidden("Permission denied"),
            ErrorKind::Invalid => Self::bad_request(error.message()),
            ErrorKind::Conflict => Self::conflict(error.message()),
            ErrorKind::Limit => Self::new(429, "TooManyRequests", error.message()),
            ErrorKind::Unavailable => {
                let message = "The server is busy, try again shortly";
                Self::new(503, "ServiceUnavailable", message)
            }
            _ => {
                acloud::log::error!("{error}");
                Self::new(500, "Internal", "Internal Server Error")
            }
        }
    }
}

impl From<Fault> for Refusal {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Missing => Self::not_found(),
            Fault::Denied(reason) => Self::forbidden(reason),
            Fault::Changed => Self::precondition("The contact is not in the expected state"),
            Fault::Exists => Self::not_allowed("The resource you tried to create already exists"),
            Fault::UidTaken(uid) => {
                Self::conflict(format!("The UID {uid} is already used by another contact"))
                    .naming("<card:no-uid-conflict/>")
            }
            Fault::Full(reason) => Self::new(507, "InsufficientStorage", reason),
            Fault::TooLarge => Self::too_large(LARGEST_CARD).naming("<card:max-resource-size/>"),
            Fault::Invalid(reason) => {
                Self::bad_request(reason).naming("<card:valid-address-data/>")
            }
            Fault::Platform(error) => error.into(),
        }
    }
}
