#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::connected::account::{self, AddressOf, KeyOf, NameOf};
    use crate::owner::Whose;
    use crate::wishes;

    #[post("/mailboxes")]
    fn connect(input: Json<AddressOf>) -> Result<Answer> {
        data(&account::start(&input.address)?)
    }

    #[post("/mailboxes/{id}/password")]
    fn enter(id: Id, input: Json<KeyOf>) -> Result<Answer> {
        account::enter(id, &input)?;
        Ok(done())
    }

    #[put("/mailboxes/{id}/name")]
    fn call(id: Id, input: Json<NameOf>) -> Result<Answer> {
        account::name(id, &input.name)?;
        Ok(done())
    }

    #[post("/stuck")]
    fn try_again(whose: Query<Whose>) -> Result<Answer> {
        wishes::try_again(&whose.owner()?.id)?;
        Ok(done())
    }

    #[delete("/stuck")]
    fn leave_it(whose: Query<Whose>) -> Result<Answer> {
        wishes::leave_it(&whose.owner()?.id)?;
        Ok(done())
    }

    #[delete("/mailboxes/{id}")]
    fn disconnect(id: Id) -> Result<Answer> {
        account::remove(id)?;
        Ok(done())
    }

    #[delete("/inherited/{id}")]
    fn drop_inherited(id: Id) -> Result<Answer> {
        crate::inherited::remove(id)?;
        Ok(done())
    }
}
