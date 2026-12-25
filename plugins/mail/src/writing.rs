#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::addressees;
    use crate::compose::{self, Written};
    use crate::inputs::*;
    use crate::mailbox::Folders;
    use crate::outbox;
    use crate::people::Me;
    use crate::snippets::{self, SignatureInput, TemplateInput};

    #[post("/drafts")]
    fn save(written: Json<Written>) -> Result<Answer> {
        data(&compose::save(&me()?.id, written.0)?)
    }

    #[get("/drafts/{id}")]
    fn open(id: String, query: Query<LineQuery>) -> Result<Answer> {
        let me = Me::load()?;
        let id = crate::held::newest(&me.id, &id, &query.line)?;
        data(&compose::open(&me, &id)?)
    }

    #[delete("/drafts/{id}")]
    fn discard(id: String) -> Result<Answer> {
        compose::discard(&Me::load()?, &Folders::load()?, &id)?;
        Ok(done())
    }

    #[post("/send")]
    fn send(written: Json<Written>) -> Result<Answer> {
        data(&compose::send(&me()?.id, written.0)?)
    }

    #[post("/cancel")]
    fn cancel(input: Json<CancelInput>) -> Result<Answer> {
        let draft = outbox::cancel(&me()?.id, &input.submission)?;
        data(&Cancelled { draft })
    }

    #[delete("/troubles/{id}")]
    fn dismiss(id: Id) -> Result<Answer> {
        outbox::dismiss(&me()?.id, id)?;
        Ok(done())
    }

    #[get("/suggest")]
    fn suggest(query: Query<TextQuery>) -> Result<Answer> {
        data(&addressees::suggest(&query.text)?)
    }

    #[get("/templates", read_only)]
    fn templates() -> Result<Answer> {
        data(&snippets::templates(&me()?.id)?)
    }

    #[post("/templates")]
    fn new_template(input: Json<TemplateInput>) -> Result<Answer> {
        snippets::save_template(&me()?.id, None, input.0)?;
        Ok(done())
    }

    #[put("/templates/{id}")]
    fn change_template(id: Id, input: Json<TemplateInput>) -> Result<Answer> {
        snippets::save_template(&me()?.id, Some(id), input.0)?;
        Ok(done())
    }

    #[delete("/templates/{id}")]
    fn delete_template(id: Id) -> Result<Answer> {
        snippets::delete_template(&me()?.id, id)?;
        Ok(done())
    }

    #[post("/signatures")]
    fn new_signature(input: Json<SignatureInput>) -> Result<Answer> {
        snippets::save_signature(&me()?.id, None, input.0)?;
        Ok(done())
    }

    #[put("/signatures/{id}")]
    fn change_signature(id: Id, input: Json<SignatureInput>) -> Result<Answer> {
        snippets::save_signature(&me()?.id, Some(id), input.0)?;
        Ok(done())
    }

    #[delete("/signatures/{id}")]
    fn delete_signature(id: Id) -> Result<Answer> {
        snippets::delete_signature(&me()?.id, id)?;
        Ok(done())
    }
}
