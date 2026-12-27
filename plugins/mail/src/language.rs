use acloud::prelude::*;

pub fn german() -> bool {
    let actor = me().ok();
    let language = actor.and_then(|actor| actor.language);
    language.is_some_and(|language| language.starts_with("de"))
}

pub fn say<'a>(en: &'a str, de: &'a str) -> &'a str {
    if german() { de } else { en }
}

pub fn refuse(en: &str, de: &str) -> Error {
    Error::invalid(say(en, de))
}
