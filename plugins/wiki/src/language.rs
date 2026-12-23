use acloud::prelude::*;

pub fn is_german(actor: &Actor) -> bool {
    actor
        .language
        .as_deref()
        .is_some_and(|language| language.starts_with("de"))
}

pub fn speaking(actor: Actor, language: &str) -> Actor {
    if language.is_empty() {
        return actor;
    }
    Actor {
        language: Some(language.chars().take(10).collect()),
        ..actor
    }
}

pub fn pick<'a>(german: bool, de: &'a str, en: &'a str) -> &'a str {
    if german { de } else { en }
}

pub fn refuse(en: &str, de: &str) -> Error {
    let german = me().is_ok_and(|actor| is_german(&actor));
    Error::invalid(pick(german, de, en))
}
