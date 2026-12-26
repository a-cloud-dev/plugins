#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done, files, show};
    use acloud::prelude::*;

    use crate::farewell;
    use crate::filters::{self, FilterInput};
    use crate::forwarding;
    use crate::frame;
    use crate::hooks::boxes;
    use crate::import;
    use crate::inputs::*;
    use crate::labels::{self, LabelInput};
    use crate::language::refuse;
    use crate::listing::Sight;
    use crate::mailbox::{self, Absence, Folders};
    use crate::people::Me;
    use crate::prefs::{self, Prefs};
    use crate::snippets;
    use crate::sorting;
    use crate::subscriptions;
    use crate::views::Setup;

    #[get("/settings")]
    fn settings(query: Query<TabQuery>) -> Result<Answer> {
        let me = Me::load()?;
        mailbox::on_behalf_of(&me.id, || setup(&me, &query))
    }

    fn setup(me: &Me, query: &TabQuery) -> Result<Answer> {
        let folders = Folders::load()?;
        let shown = Prefs::from(&prefs::load(&me.id)?);
        let sight = Sight::load(me, &folders)?;
        let page = show(&Setup {
            frame: frame::load(me, &folders, &sight, shown, &mailbox::keywords()?)?,
            tab: query.tab.clone(),
            filters: filters::all(&me.id, &folders)?,
            forwards: forwarding::all(&me.id)?,
            absence: mailbox::absence()?,
            templates: snippets::templates(&me.id)?,
            subscriptions: match query.tab.as_str() {
                "subscriptions" => subscriptions::all(&me.id)?,
                _ => Vec::new(),
            },
            imports: match query.tab.as_str() {
                "import" => import::all(&me.id)?,
                _ => Vec::new(),
            },
        })?;
        Ok(page.watch(boxes(&me.id), &["frame", "imports"]))
    }

    #[put("/prefs")]
    fn save_prefs(input: Json<Prefs>) -> Result<Answer> {
        prefs::save(&me()?.id, input.0)?;
        Ok(done())
    }

    #[put("/absence")]
    fn save_absence(input: Json<Absence>) -> Result<Answer> {
        if input.enabled && input.text.trim().is_empty() {
            return Err(refuse(
                "Write the reply people get.",
                "Schreib die Antwort, die andere bekommen.",
            ));
        }
        if let (Some(start), Some(end)) = (input.start, input.end)
            && end <= start
        {
            return Err(refuse(
                "The last day is before the first.",
                "Der letzte Tag liegt vor dem ersten.",
            ));
        }
        mailbox::set_absence(&input)?;
        Ok(done())
    }

    #[post("/imports")]
    fn new_import(input: Json<import::Start>) -> Result<Answer> {
        data(&import::start(&me()?.id, &files(), &input)?)
    }

    #[post("/imports/{id}/piece")]
    fn next_piece(id: Id, input: Json<import::Piece>) -> Result<Answer> {
        import::go_on(&me()?.id, id, &files(), &input)?;
        Ok(done())
    }

    #[post("/imports/{id}/again")]
    fn go_on(id: Id) -> Result<Answer> {
        import::again(&me()?.id, id)?;
        Ok(done())
    }

    #[delete("/imports/{id}")]
    fn drop_import(id: Id) -> Result<Answer> {
        import::drop(&me()?.id, id)?;
        Ok(done())
    }

    #[post("/labels")]
    fn new_label(input: Json<LabelInput>) -> Result<Answer> {
        data(&labels::create(&me()?.id, &input)?)
    }

    #[put("/labels/{keyword}")]
    fn change_label(keyword: String, input: Json<LabelInput>) -> Result<Answer> {
        labels::change(&me()?.id, &keyword, &input)?;
        Ok(done())
    }

    #[delete("/labels/{keyword}")]
    fn delete_label(keyword: String) -> Result<Answer> {
        labels::delete(&me()?.id, &keyword)?;
        Ok(done())
    }

    fn folder_name(input: &NameInput) -> Result<String> {
        let name = input.name.trim();
        if name.is_empty() || name.len() > 200 {
            return Err(refuse(
                "A folder needs a name.",
                "Ein Ordner braucht einen Namen.",
            ));
        }
        Ok(name.to_owned())
    }

    fn named(error: Error) -> Error {
        match error.kind() {
            acloud::ErrorKind::Conflict => refuse(
                "A folder with this name exists.",
                "Einen Ordner mit diesem Namen gibt es schon.",
            ),
            _ => error,
        }
    }

    #[post("/folders")]
    fn new_folder(input: Json<NameInput>) -> Result<Answer> {
        let made = mailbox::create_folder(&folder_name(&input)?).map_err(named)?;
        data(&made)
    }

    #[put("/folders/{id}")]
    fn rename_folder(id: String, input: Json<NameInput>) -> Result<Answer> {
        mailbox::rename_folder(&id, &folder_name(&input)?).map_err(named)?;
        Ok(done())
    }

    #[delete("/folders/{id}")]
    fn delete_folder(id: String) -> Result<Answer> {
        mailbox::delete_folder(&id)?;
        Ok(done())
    }

    #[post("/filters")]
    fn new_filter(input: Json<FilterInput>) -> Result<Answer> {
        let me = me()?;
        let id = filters::create(&me.id, &Folders::load()?, input.0)?;
        data(&id)
    }

    #[put("/filters/{id}")]
    fn change_filter(id: Id, input: Json<FilterInput>) -> Result<Answer> {
        let me = me()?;
        filters::change(&me.id, &Folders::load()?, id, input.0)?;
        Ok(done())
    }

    #[delete("/filters/{id}")]
    fn delete_filter(id: Id) -> Result<Answer> {
        filters::delete(&me()?.id, &Folders::load()?, id)?;
        Ok(done())
    }

    #[post("/filters/{id}/apply")]
    fn apply_filter(id: Id, input: Json<ApplyInput>) -> Result<Answer> {
        let me = Me::load()?;
        let folders = Folders::load()?;
        data(&sorting::apply(&me, &folders, id, input.after.as_deref())?)
    }

    #[post("/forwards")]
    fn new_forward(input: Json<AddressInput>) -> Result<Answer> {
        forwarding::add(&Me::load()?, &input.address)?;
        Ok(done())
    }

    #[post("/forwards/{id}/code")]
    fn confirm_forward(id: Id, input: Json<CodeInput>) -> Result<Answer> {
        data(&forwarding::confirm(&me()?.id, id, &input.code)?)
    }

    #[put("/forwards/{id}")]
    fn forward_everything(id: Id, input: Json<SwitchInput>) -> Result<Answer> {
        forwarding::set_everything(&me()?.id, id, input.on)?;
        Ok(done())
    }

    #[delete("/forwards/{id}")]
    fn delete_forward(id: Id) -> Result<Answer> {
        forwarding::delete(&me()?.id, id)?;
        Ok(done())
    }

    #[post("/leave")]
    fn leave(input: Json<LeaveInput>) -> Result<Answer> {
        let person = me()?.id;
        match input.message.is_empty() {
            true => farewell::from_address(&person, &input.address)?,
            false => farewell::from_message(&person, &input.message)?,
        }
        Ok(done())
    }

    #[post("/block")]
    fn block(input: Json<BlockInput>) -> Result<Answer> {
        let folders = Folders::load()?;
        filters::block(&me()?.id, &folders, &input.address, input.on)?;
        Ok(done())
    }
}
