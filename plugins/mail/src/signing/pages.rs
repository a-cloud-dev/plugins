#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, done};
    use acloud::prelude::*;

    use crate::gate;
    use crate::signing::{is_administrator, keys, zones};

    fn administrator() -> Result<()> {
        match is_administrator()? {
            true => Ok(()),
            false => Err(Error::denied()),
        }
    }

    #[post("/domains/check")]
    fn check() -> Result<Answer> {
        administrator()?;
        zones::ask_again()?;
        gate::call(gate::RECORDS)?;
        Ok(done())
    }

    #[data]
    struct KeyInput {
        #[serde(default)]
        exposed: bool,
    }

    #[post("/domains/key")]
    fn change_key(input: Json<KeyInput>) -> Result<Answer> {
        administrator()?;
        match input.exposed {
            true => keys::replace_at_once()?,
            false => keys::change()?,
        }
        gate::call(gate::RECORDS)?;
        Ok(done())
    }
}
