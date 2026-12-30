#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done, files, show};
    use acloud::prelude::*;

    use crate::connected;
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
    use crate::owner::Whose;
    use crate::people::Me;
    use crate::prefs::{self, Prefs};
    use crate::signing;
    use crate::snippets;
    use crate::sorting;
    use crate::subscriptions;
    use crate::views::Setup;

    #[get("/settings")]
    fn settings(whose: Query<Whose>, query: Query<TabQuery>) -> Result<Answer> {
        let _owner = whose.owner()?;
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
                "filters" => subscriptions::all(&me.id)?,
                _ => Vec::new(),
            },
            imports: match query.tab.as_str() {
                "accounts" => import::all(&me.id)?,
                _ => Vec::new(),
            },
            accounts: match query.tab.as_str() {
                "accounts" => connected::rows(&acloud::me()?.id)?,
                _ => Vec::new(),
            },
            inherited: match query.tab.as_str() {
                "accounts" => frame::inherited(&acloud::me()?.id)?,
                _ => Vec::new(),
            },
            signing: signing::view(&query.tab)?,
        })?;
        let page = frame::watched(page, me, &["frame", "imports"])?;
        let page = page.watch(signing::topic(), &["signing"]);
        let mut owners = connected::owners(&acloud::me()?.id)?;
        owners.push(acloud::me()?.id);
        let page = owners.iter().fold(page, |page, one| {
            page.watch(boxes(one), &["accounts", "inherited"])
        });
        Ok(page)
    }

    #[put("/prefs")]
    fn save_prefs(whose: Query<Whose>, input: Json<Prefs>) -> Result<Answer> {
        let owner = whose.owner()?;
        prefs::save(&owner.id, input.0)?;
        Ok(done())
    }

    #[put("/absence")]
    fn save_absence(whose: Query<Whose>, input: Json<Absence>) -> Result<Answer> {
        let _owner = whose.owner()?;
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
    fn new_import(whose: Query<Whose>, input: Json<import::Start>) -> Result<Answer> {
        let owner = whose.owner()?;
        data(&import::start(&owner.id, &files(), &input)?)
    }

    #[post("/imports/{id}/piece")]
    fn next_piece(whose: Query<Whose>, id: Id, input: Json<import::Piece>) -> Result<Answer> {
        let owner = whose.owner()?;
        import::go_on(&owner.id, id, &files(), &input)?;
        Ok(done())
    }

    #[post("/imports/{id}/again")]
    fn go_on(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        import::again(&owner.id, id)?;
        Ok(done())
    }

    #[delete("/imports/{id}")]
    fn drop_import(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        import::drop(&owner.id, id)?;
        Ok(done())
    }

    #[post("/labels")]
    fn new_label(whose: Query<Whose>, input: Json<LabelInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        data(&labels::create(&owner.id, &input)?)
    }

    #[put("/labels/{keyword}")]
    fn change_label(
        whose: Query<Whose>,
        keyword: String,
        input: Json<LabelInput>,
    ) -> Result<Answer> {
        let owner = whose.owner()?;
        labels::change(&owner.id, &keyword, &input)?;
        Ok(done())
    }

    #[delete("/labels/{keyword}")]
    fn delete_label(whose: Query<Whose>, keyword: String) -> Result<Answer> {
        let owner = whose.owner()?;
        let rest = labels::delete(&owner.id, &keyword)?;
        data(&Unlabelled { rest })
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

    fn changeable(owner: &str) -> Result<()> {
        match connected::is_connected(owner) {
            true => Err(refuse(
                "The folders of this mailbox are changed at its provider.",
                "Die Ordner dieses Postfachs änderst du bei seinem Anbieter.",
            )),
            false => Ok(()),
        }
    }

    #[post("/folders")]
    fn new_folder(whose: Query<Whose>, input: Json<NameInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        changeable(&owner.id)?;
        let made = mailbox::create_folder(&folder_name(&input)?).map_err(named)?;
        data(&made)
    }

    #[put("/folders/{id}")]
    fn rename_folder(whose: Query<Whose>, id: String, input: Json<NameInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        changeable(&owner.id)?;
        mailbox::rename_folder(&id, &folder_name(&input)?).map_err(named)?;
        Ok(done())
    }

    #[delete("/folders/{id}")]
    fn delete_folder(whose: Query<Whose>, id: String) -> Result<Answer> {
        let owner = whose.owner()?;
        changeable(&owner.id)?;
        mailbox::delete_folder(&id)?;
        Ok(done())
    }

    #[post("/filters")]
    fn new_filter(whose: Query<Whose>, input: Json<FilterInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        let id = filters::create(&owner.id, &Folders::load()?, input.0)?;
        data(&id)
    }

    #[put("/filters/{id}")]
    fn change_filter(whose: Query<Whose>, id: Id, input: Json<FilterInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        filters::change(&owner.id, &Folders::load()?, id, input.0)?;
        Ok(done())
    }

    #[delete("/filters/{id}")]
    fn delete_filter(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        filters::delete(&owner.id, &Folders::load()?, id)?;
        Ok(done())
    }

    #[post("/filters/{id}/apply")]
    fn apply_filter(whose: Query<Whose>, id: Id, input: Json<ApplyInput>) -> Result<Answer> {
        let _owner = whose.owner()?;
        let me = Me::load()?;
        let folders = Folders::load()?;
        data(&sorting::apply(&me, &folders, id, input.after.as_deref())?)
    }

    #[post("/forwards")]
    fn new_forward(whose: Query<Whose>, input: Json<AddressInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        if connected::person_of(&owner.id)? != owner.id {
            return Err(refuse(
                "Only your own mail can be forwarded.",
                "Nur deine eigene Mail lässt sich weiterleiten.",
            ));
        }
        forwarding::add(&Me::load()?, &input.address)?;
        Ok(done())
    }

    #[post("/forwards/{id}/code")]
    fn confirm_forward(whose: Query<Whose>, id: Id, input: Json<CodeInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        data(&forwarding::confirm(&owner.id, id, &input.code)?)
    }

    #[put("/forwards/{id}")]
    fn forward_everything(whose: Query<Whose>, id: Id, input: Json<SwitchInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        forwarding::set_everything(&owner.id, id, input.on)?;
        Ok(done())
    }

    #[delete("/forwards/{id}")]
    fn delete_forward(whose: Query<Whose>, id: Id) -> Result<Answer> {
        let owner = whose.owner()?;
        forwarding::delete(&owner.id, id)?;
        Ok(done())
    }

    #[post("/leave")]
    fn leave(whose: Query<Whose>, input: Json<LeaveInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        let person = &owner.id;
        match input.message.is_empty() {
            true => farewell::from_address(person, &input.address)?,
            false => farewell::from_message(person, &input.message)?,
        }
        Ok(done())
    }

    #[post("/block")]
    fn block(whose: Query<Whose>, input: Json<BlockInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        let folders = Folders::load()?;
        filters::block(&owner.id, &folders, &input.address, input.on)?;
        Ok(done())
    }
}
