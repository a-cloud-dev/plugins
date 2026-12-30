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

    #[post("/domains/key")]
    fn change_key() -> Result<Answer> {
        administrator()?;
        keys::change()?;
        gate::call(gate::RECORDS)?;
        Ok(done())
    }
}
