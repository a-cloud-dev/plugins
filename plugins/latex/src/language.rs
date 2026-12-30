use acloud::prelude::*;

pub fn is_german() -> bool {
    me().is_ok_and(|actor| {
        actor
            .language
            .is_some_and(|language| language.starts_with("de"))
    })
}

pub fn pick<'a>(en: &'a str, de: &'a str) -> &'a str {
    if is_german() { de } else { en }
}

pub fn refuse(en: &str, de: &str) -> Error {
    Error::invalid(pick(en, de))
}
