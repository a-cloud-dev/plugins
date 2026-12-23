use acloud::prelude::*;

#[derive(Clone)]
pub struct Speaker {
    pub id: String,
    pub name: String,
    pub language: Option<String>,
}

impl From<Actor> for Speaker {
    fn from(actor: Actor) -> Self {
        Self {
            id: actor.id,
            name: actor.name,
            language: actor.language,
        }
    }
}

impl Speaker {
    pub fn me() -> Result<Self> {
        me().map(Self::from)
    }

    pub fn is_german(&self) -> bool {
        let spoken = self.language.as_deref();
        spoken.is_some_and(|language| language.starts_with("de"))
    }

    pub fn speaking(mut self, language: &str) -> Self {
        if !language.is_empty() {
            self.language = Some(language.chars().take(10).collect());
        }
        self
    }
}

pub fn pick<'a>(german: bool, de: &'a str, en: &'a str) -> &'a str {
    if german { de } else { en }
}

pub fn refuse(en: &str, de: &str) -> Error {
    let german = Speaker::me().is_ok_and(|speaker| speaker.is_german());
    Error::invalid(pick(german, de, en))
}
