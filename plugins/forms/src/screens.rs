#[acloud::pages]
mod handlers {
    use std::collections::BTreeMap;

    use acloud::pages::{Answer, data, done, files, redirect, show};
    use acloud::prelude::*;

    use crate::approval::Spoken;
    use crate::brands::{BrandInput, Chosen, Part, Standard};
    use crate::change::Change;
    use crate::paper::Rules;
    use crate::replies::Points;
    use crate::results::{ExportKind, Only, Place, ResultsInput, Wish};
    use crate::sending::Filled;
    use crate::sharing::Given;
    use crate::views::{self, HomeInput};
    use crate::{
        approval, brands, designs, editing, for_me, forms, pictures, reminding, replies, results,
        sending, sharing, telling,
    };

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
        let page = page.watch(
            Subject::new("form", id),
            &["sheets", "frame", "rules", "brand"],
        );
        brands::dressed(id, pictures::shown(id, page)?)
    }

    #[get("/forms/{id}/look", read_only)]
    fn look(id: Id) -> Result<Answer> {
        brands::dressed(id, pictures::shown(id, show(&views::look(id)?)?)?)
    }

    #[data]
    struct FromFiles {
        file: String,
    }

    #[post("/forms/{id}/pictures/taken")]
    fn take_picture(id: Id, input: Json<FromFiles>) -> Result<Answer> {
        data(&editing::take_picture(id, &input.file)?)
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
        editing::set_state(id, &input.state)?;
        Ok(done())
    }

    #[data]
    struct Wished {
        design: String,
    }

    #[post("/forms/{id}/design")]
    fn choose_design(id: Id, input: Json<Wished>) -> Result<Answer> {
        data(&designs::choose(id, &input.design)?)
    }

    #[get("/f/{id}", read_only)]
    fn fill(id: Id, given: Query<BTreeMap<String, String>>) -> Result<Answer> {
        brands::dressed(id, pictures::shown(id, show(&views::fill(id, given.0)?)?)?)
    }

    #[post("/f/{id}")]
    fn send(id: Id, input: Json<Filled>) -> Result<Answer> {
        sending::send(id, &input, &files())
    }

    #[put("/forms/{id}/rules")]
    fn set_rules(id: Id, input: Json<Rules>) -> Result<Answer> {
        editing::set_rules(id, input.0)?;
        Ok(done())
    }

    #[post("/forms/{id}/save")]
    fn save(id: Id, input: Json<Place>) -> Result<Answer> {
        data(&results::save(id, &input)?)
    }

    #[post("/forms/{id}/table")]
    fn connect(id: Id, input: Json<Wish>) -> Result<Answer> {
        data(&results::connect(id, input.0)?)
    }

    #[put("/forms/{id}/table")]
    fn refresh(id: Id) -> Result<Answer> {
        data(&results::refresh(id)?)
    }

    #[delete("/forms/{id}/table")]
    fn leave(id: Id) -> Result<Answer> {
        results::leave(id)?;
        Ok(done())
    }

    #[data]
    struct Tell {
        tell: String,
    }

    #[put("/forms/{id}/tell")]
    fn tell(id: Id, input: Json<Tell>) -> Result<Answer> {
        telling::choose(id, &input.tell)?;
        Ok(done())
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
        #[serde(flatten)]
        only: Only,
    }

    #[get("/forms/{id}/export")]
    fn export(id: Id, input: Query<Wanted>) -> Result<Answer> {
        let wanted = input.0;
        results::exported(id, wanted.kind, wanted.only)
    }

    #[get("/forms/{id}/export/fits", read_only)]
    fn export_fits(id: Id, input: Query<Only>) -> Result<Answer> {
        results::fits(id, &input)?;
        data(&true)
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

    #[put("/forms/{id}/brand")]
    fn set_brand(id: Id, input: Json<Chosen>) -> Result<Answer> {
        brands::choose(id, input.brand)?;
        Ok(done())
    }

    #[get("/brands", read_only)]
    fn brands() -> Result<Answer> {
        brands::page()
    }

    #[post("/brands")]
    fn add_brand(input: Json<BrandInput>) -> Result<Answer> {
        brands::add(&input)?;
        Ok(done())
    }

    #[put("/brands/{id}")]
    fn change_brand(id: Id, input: Json<BrandInput>) -> Result<Answer> {
        brands::change(id, &input)?;
        Ok(done())
    }

    #[put("/brands/{id}/logo")]
    fn set_logo(id: Id) -> Result<Answer> {
        brands::set_file(id, Part::Logo, &files())?;
        Ok(done())
    }

    #[put("/brands/{id}/picture")]
    fn set_brand_picture(id: Id) -> Result<Answer> {
        brands::set_file(id, Part::Picture, &files())?;
        Ok(done())
    }

    #[post("/brands/{id}/logo/taken")]
    fn take_logo(id: Id, input: Json<FromFiles>) -> Result<Answer> {
        brands::take_file(id, Part::Logo, &input.file)?;
        Ok(done())
    }

    #[post("/brands/{id}/picture/taken")]
    fn take_brand_picture(id: Id, input: Json<FromFiles>) -> Result<Answer> {
        brands::take_file(id, Part::Picture, &input.file)?;
        Ok(done())
    }

    #[delete("/brands/{id}")]
    fn remove_brand(id: Id) -> Result<Answer> {
        brands::remove(id)?;
        Ok(done())
    }

    #[get("/brands/{id}/people", read_only)]
    fn brand_people(id: Id) -> Result<Answer> {
        data(&brands::people(id)?)
    }

    #[put("/brands/{id}/people")]
    fn give_brand(id: Id, input: Json<Given>) -> Result<Answer> {
        data(&brands::give(id, &input)?)
    }

    #[put("/brands/{id}/wide")]
    fn set_brand_wide(id: Id, input: Json<Wide>) -> Result<Answer> {
        data(&brands::set_wide(id, input.wide)?)
    }

    #[put("/brands/{id}/standard")]
    fn set_standard(id: Id, input: Json<Standard>) -> Result<Answer> {
        brands::set_standard(id, input.standard)?;
        Ok(done())
    }

    #[get("/for-me", read_only)]
    fn for_me() -> Result<Answer> {
        show(&for_me::show()?)
    }

    #[get("/a/{code}", read_only)]
    fn reply(code: String) -> Result<Answer> {
        replies::show(&code)
    }

    #[post("/a/{code}/say")]
    fn say(code: String, input: Json<Spoken>) -> Result<Answer> {
        replies::say(&code, &input)?;
        Ok(done())
    }

    #[put("/a/{code}/points")]
    fn mark(code: String, input: Json<Points>) -> Result<Answer> {
        replies::mark(&code, &input)?;
        Ok(done())
    }

    #[put("/forms/{id}/approvers")]
    fn choose_approver(id: Id, input: Json<approval::Chosen>) -> Result<Answer> {
        approval::choose(id, &input)?;
        Ok(done())
    }

    #[post("/forms/{id}/remind")]
    fn remind(id: Id) -> Result<Answer> {
        data(&reminding::remind(id)?)
    }

    #[get("/people", read_only)]
    fn search_people(input: Query<Asked>) -> Result<Answer> {
        data(&sharing::suggested(&input.q)?)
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
