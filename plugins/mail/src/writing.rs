#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::addressees;
    use crate::compose::{self, Written};
    use crate::inputs::*;
    use crate::mailbox::{self, Folders};
    use crate::outbox;
    use crate::owner::Whose;
    use crate::people::Me;
    use crate::snippets::{self, SignatureInput, TemplateInput};
    use crate::unanswered;

    #[post("/drafts")]
    fn save(whose: Query<Whose>, written: Json<Written>) -> Result<Answer> {
        let owner = whose.owner()?;
        data(&compose::save(&owner.id, written.0)?)
    }

    #[get("/drafts/{id}")]
    fn open(whose: Query<Whose>, id: String, query: Query<LineQuery>) -> Result<Answer> {
        let _owner = whose.owner()?;
        let me = Me::load()?;
        let id = crate::held::newest(&me.id, &id, &query.line)?;
        data(&compose::open(&me, &id)?)
    }

    #[delete("/drafts/{id}")]
    fn discard(whose: Query<Whose>, id: String) -> Result<Answer> {
        let _owner = whose.owner()?;
        compose::discard(&Me::load()?, &Folders::load()?, &id)?;
        Ok(done())
    }

    #[post("/send")]
    fn send(whose: Query<Whose>, written: Json<Written>) -> Result<Answer> {
        let owner = whose.owner()?;
        data(&compose::send(&owner.id, written.0)?)
    }

    #[post("/cancel")]
    fn cancel(whose: Query<Whose>, input: Json<CancelInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        let draft = outbox::cancel(&owner.id, &input.submission)?;
        data(&Cancelled { draft })
    }

    #[delete("/troubles/{id}")]
    fn dismiss(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        outbox::dismiss(&owner.id, id)?;
        Ok(done())
    }

    #[post("/troubles/{id}/again")]
    fn again(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        outbox::again(&owner.id, id)?;
        Ok(done())
    }

    #[get("/suggest")]
    fn suggest(whose: Query<Whose>, query: Query<TextQuery>) -> Result<Answer> {
        let _owner = whose.owner()?;
        data(&addressees::suggest(&query.text)?)
    }

    #[get("/suggest/group")]
    fn group(whose: Query<Whose>, query: Query<TextQuery>) -> Result<Answer> {
        let _owner = whose.owner()?;
        data(&mailbox::members(&query.text)?)
    }

    #[post("/unanswered")]
    fn hide(whose: Query<Whose>, input: Json<MessageInput>) -> Result<Answer> {
        let _owner = whose.owner()?;
        unanswered::hide(&input.message)?;
        Ok(done())
    }

    #[get("/templates", read_only)]
    fn templates(whose: Query<Whose>) -> Result<Answer> {
        let owner = whose.owner()?;
        data(&snippets::templates(&owner.id)?)
    }

    #[post("/templates")]
    fn new_template(whose: Query<Whose>, input: Json<TemplateInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        snippets::save_template(&owner.id, None, input.0)?;
        Ok(done())
    }

    #[put("/templates/{id}")]
    fn change_template(whose: Query<Whose>, id: Id, input: Json<TemplateInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        snippets::save_template(&owner.id, Some(id), input.0)?;
        Ok(done())
    }

    #[delete("/templates/{id}")]
    fn delete_template(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        snippets::delete_template(&owner.id, id)?;
        Ok(done())
    }

    #[post("/signatures")]
    fn new_signature(whose: Query<Whose>, input: Json<SignatureInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        snippets::save_signature(&owner.id, None, input.0)?;
        Ok(done())
    }

    #[put("/signatures/{id}")]
    fn change_signature(
        whose: Query<Whose>,
        id: Id,
        input: Json<SignatureInput>,
    ) -> Result<Answer> {
        let owner = whose.owner()?;
        snippets::save_signature(&owner.id, Some(id), input.0)?;
        Ok(done())
    }

    #[delete("/signatures/{id}")]
    fn delete_signature(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        snippets::delete_signature(&owner.id, id)?;
        Ok(done())
    }
}
