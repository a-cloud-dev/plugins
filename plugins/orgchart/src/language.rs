use acloud::prelude::*;

pub fn german() -> bool {
    me().is_ok_and(|actor| {
        let language = actor.language.unwrap_or_default();
        language.starts_with("de")
    })
}

pub fn say(en: &str, de: &str) -> String {
    if german() { de } else { en }.to_owned()
}

pub fn refuse(en: &str, de: &str) -> Error {
    Error::invalid(say(en, de))
}
