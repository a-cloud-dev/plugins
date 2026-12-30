#[acloud::pages]
mod handlers {
    use acloud::pages::{Answer, data, done, files, redirect, show};
    use acloud::prelude::*;

    use crate::change::Change;
    use crate::paper::Rules;
    use crate::results::{ExportKind, ResultsInput};
    use crate::sending::Filled;
    use crate::sharing::Given;
    use crate::views::{self, HomeInput};
    use crate::{editing, forms, pictures, results, sending, sharing};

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

    #[get("/f/{id}", read_only)]
    fn fill(id: Id) -> Result<Answer> {
        pictures::shown(id, show(&views::fill(id)?)?)
    }

    #[post("/f/{id}")]
    fn send(id: Id, input: Json<Filled>) -> Result<Answer> {
        sending::send(id, input.0, &files())
    }

    #[put("/forms/{id}/rules")]
    fn set_rules(id: Id, input: Json<Rules>) -> Result<Answer> {
        data(&editing::set_rules(id, input.0)?)
    }

    #[get("/forms/{id}/settings", read_only)]
    fn settings(id: Id) -> Result<Answer> {
        let page = show(&views::settings(id)?)?;
        Ok(page.watch(Subject::new("form", id), &["frame", "rules"]))
    }

    #[get("/forms/{id}/answers", read_only)]
    fn answers(id: Id, input: Query<ResultsInput>) -> Result<Answer> {
        results::answers(id, input.0)
    }

    #[delete("/forms/{id}/answers/{code}")]
    fn remove_answer(id: Id, code: String) -> Result<Answer> {
        results::remove(id, &code)?;
        Ok(done())
    }

    #[data]
    struct Wanted {
        kind: ExportKind,
    }

    #[get("/forms/{id}/export")]
    fn export(id: Id, input: Query<Wanted>) -> Result<Answer> {
        results::exported(id, input.kind)
    }

    #[get("/forms/{id}/people", read_only)]
    fn people(id: Id) -> Result<Answer> {
        data(&sharing::list(id)?)
    }

    #[data]
    struct Asked {
        #[serde(default)]
        q: String,
    }

    #[get("/forms/{id}/people/find", read_only)]
    fn find_people(id: Id, input: Query<Asked>) -> Result<Answer> {
        data(&sharing::find(id, &input.q)?)
    }

    #[put("/forms/{id}/people")]
    fn give(id: Id, input: Json<Given>) -> Result<Answer> {
        data(&sharing::give(id, &input)?)
    }

    #[data]
    struct Wide {
        wide: bool,
    }

    #[put("/forms/{id}/wide")]
    fn set_wide(id: Id, input: Json<Wide>) -> Result<Answer> {
        data(&sharing::set_wide(id, input.wide)?)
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
