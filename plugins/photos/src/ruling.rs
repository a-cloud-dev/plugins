use acloud::prelude::*;

const AT_NIGHT: &str = "night";
const HOURS: i64 = 24;

#[derive(Settings)]
struct Options {
    #[setting(default = true)]
    faces: bool,
    #[setting(default = "always")]
    first_look: String,
    #[setting(default = 22)]
    night_from: i64,
    #[setting(default = 6)]
    night_to: i64,
}

pub struct Night {
    pub from: i64,
    pub to: i64,
}

pub fn has_faces() -> Result<bool> {
    Ok(Options::load()?.faces)
}

pub fn night() -> Result<Option<Night>> {
    let options = Options::load()?;
    let night = Night {
        from: options.night_from.rem_euclid(HOURS),
        to: options.night_to.rem_euclid(HOURS),
    };
    Ok((options.first_look == AT_NIGHT && night.from != night.to).then_some(night))
}
