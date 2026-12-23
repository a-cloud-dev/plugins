use acloud::{Error, ErrorKind, Result, me};

pub fn pick(en: &str, de: &str) -> String {
    let is_german = me()
        .ok()
        .and_then(|actor| actor.language)
        .is_some_and(|language| language.starts_with("de"));
    if is_german {
        de.to_owned()
    } else {
        en.to_owned()
    }
}

pub fn invalid(en: &str, de: &str) -> Error {
    Error::invalid(pick(en, de))
}

pub fn conflict(en: &str, de: &str) -> Error {
    Error::conflict(pick(en, de))
}

pub fn not_found() -> Error {
    Error::new(
        ErrorKind::NotFound,
        pick("This was not found.", "Das wurde nicht gefunden."),
    )
}

pub fn denied(en: &str, de: &str) -> Error {
    Error::new(ErrorKind::Denied, pick(en, de))
}

pub fn named<T>(result: Result<T>, en: &str, de: &str) -> Result<T> {
    result.map_err(|error| match error.kind() {
        ErrorKind::Conflict => conflict(en, de),
        _ => error,
    })
}
