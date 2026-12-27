use acloud::prelude::*;

fn is_german(actor: &Actor) -> bool {
    let language = actor.language.as_deref().unwrap_or_default();
    language.starts_with("de")
}

pub fn german() -> bool {
    me().is_ok_and(|actor| is_german(&actor))
}

pub fn refuse(en: &str, de: &str) -> Error {
    Error::invalid(if german() { de } else { en })
}
