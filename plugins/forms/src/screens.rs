#[acloud::pages]
mod handlers {
    use acloud::pages::{Answer, data, done, files, redirect, show};
    use acloud::prelude::*;

    use crate::change::Change;
    use crate::views::{self, HomeInput};
    use crate::{editing, forms, pictures};

    #[get("/", read_only)]
    fn home(input: Query<HomeInput>) -> Result<Answer> {
        show(&views::home(input.0)?)
    }

    #[data]
    struct Start {
        #[serde(default)]
        starter: String,
    }

    #[post("/forms")]
    fn start(input: Json<Start>) -> Result<Answer> {
        Ok(redirect(format!(
            "/forms/{}",
            forms::start(&input.starter)?
        )))
    }

    #[get("/forms/{id}", read_only)]
    fn edit(id: Id) -> Result<Answer> {
        let page = show(&views::edit(id)?)?;
        let page = page.watch(Subject::new("form", id), &["sheets", "frame", "rules"]);
        pictures::shown(id, page)
    }

    #[get("/forms/{id}/look", read_only)]
    fn look(id: Id) -> Result<Answer> {
        pictures::shown(id, show(&views::look(id)?)?)
    }

    #[put("/forms/{id}/paper")]
    fn write(id: Id, change: Json<Change>) -> Result<Answer> {
        data(&editing::write(id, &change)?)
    }

    #[post("/forms/{id}/pictures")]
    fn add_picture(id: Id) -> Result<Answer> {
        data(&editing::add_picture(id, &files())?)
    }

    #[data]
    struct State {
        state: String,
    }

    #[put("/forms/{id}/state")]
    fn set_state(id: Id, input: Json<State>) -> Result<Answer> {
        data(&editing::set_state(id, &input.state)?)
    }

    #[post("/forms/{id}/copy")]
    fn copy(id: Id) -> Result<Answer> {
        Ok(redirect(format!("/forms/{}", forms::copy(id)?)))
    }

    #[delete("/forms/{id}")]
    fn put_away(id: Id) -> Result<Answer> {
        forms::put_away(id, true)?;
        Ok(done())
    }

    #[post("/forms/{id}/back")]
    fn bring_back(id: Id) -> Result<Answer> {
        forms::put_away(id, false)?;
        Ok(done())
    }

    #[delete("/bin/{id}")]
    fn erase(id: Id) -> Result<Answer> {
        forms::erase(id)?;
        Ok(done())
    }
}
