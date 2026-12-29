use std::cell::RefCell;

use acloud::{Error, ErrorKind, Result, me};

#[derive(Clone, Copy)]
pub struct Tongue {
    is_german: bool,
}

impl Tongue {
    pub fn of(language: Option<&str>) -> Self {
        let is_german = language.is_some_and(|language| language.starts_with("de"));
        Self { is_german }
    }

    pub fn say(self, (en, de): (&str, &str)) -> String {
        if self.is_german { de } else { en }.to_owned()
    }
}

thread_local! {
    static SPOKEN: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn speaking<T>(language: Option<String>, work: impl FnOnce() -> T) -> T {
    let before = SPOKEN.replace(Some(language.unwrap_or_default()));
    let result = work();
    SPOKEN.set(before);
    result
}

pub fn pick(en: &str, de: &str) -> String {
    let own = || me().ok().and_then(|actor| actor.language);
    let language = SPOKEN.with_borrow(Clone::clone).or_else(own);
    Tongue::of(language.as_deref()).say((en, de))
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
