#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::connected::account::{self, AddressOf, KeyOf};

    #[post("/mailboxes")]
    fn connect(input: Json<AddressOf>) -> Result<Answer> {
        data(&account::start(&input.address)?)
    }

    #[post("/mailboxes/{id}/password")]
    fn enter(id: Id, input: Json<KeyOf>) -> Result<Answer> {
        account::enter(id, &input)?;
        Ok(done())
    }

    #[delete("/mailboxes/{id}")]
    fn disconnect(id: Id) -> Result<Answer> {
        account::remove(id)?;
        Ok(done())
    }
}
