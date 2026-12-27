#[acloud::pages(with = [crate::upkeep::handlers, crate::writing::handlers])]
mod handlers {
    use acloud::pages::{Answer, Presentation, data, done, show};
    use acloud::prelude::*;

    use crate::category;
    use crate::conversation;
    use crate::deeds::{self, Deed, Doer};
    use crate::everything;
    use crate::frame;
    use crate::handed;
    use crate::hooks::boxes;
    use crate::index;
    use crate::inputs::*;
    use crate::invitation;
    use crate::listing::{self, Listing, Sight};
    use crate::mailbox::{self, Folders, Kind};
    use crate::peek;
    use crate::people::Me;
    use crate::places::Place;
    use crate::prefs;
    use crate::search;
    use crate::searched;
    use crate::snooze;
    use crate::undo::{self, Undo};
    use crate::views::{Mail, Original};

    fn listed(sight: &Sight<'_>, query: &MailQuery, place: &Place) -> Result<Listing> {
        let after = (!query.after.is_empty()).then_some(query.after.as_str());
        if !query.q.trim().is_empty() {
            return search::run(sight, &sight.me.id, &query.q, after);
        }
        listing::load(sight, place, query.unread == "1", after)
    }

    fn known(place: Place, folders: &Folders) -> Place {
        match &place {
            Place::Folder(id) if folders.get(id).is_none() => Place::Inbox,
            _ => place,
        }
    }

    #[get("/")]
    fn mail(query: Query<MailQuery>) -> Result<Answer> {
        let me = Me::load()?;
        mailbox::on_behalf_of(&me.id, || drawn(&me, &query))
    }

    fn drawn(me: &Me, query: &MailQuery) -> Result<Answer> {
        let mut folders = Folders::load()?;
        let row = prefs::load(&me.id)?;
        let shown = prefs::Prefs::from(&row);
        let woken = snooze::wake(&me.id, &folders)?;
        if woken {
            folders = Folders::load()?;
        }
        let place = known(Place::read(&query.r#in), &folders);
        let keywords = mailbox::keywords()?;
        let tabs = match (&place, query.q.is_empty()) {
            (Place::Inbox | Place::Category(_), true) => {
                category::tabs(&folders, shown.tabs(), &keywords)?
            }
            _ => Vec::new(),
        };
        let mut sight = Sight::load(me, &folders)?;
        sight.prefs = Some(shown.clone());
        let mut list = listed(&sight, query, &place)?;
        if place == Place::Inbox && snooze::answered(&me.id, &folders, &list)? {
            sight = Sight::load(me, &folders)?;
            sight.prefs = Some(shown.clone());
            list = listed(&sight, query, &place)?;
        }
        let more: Vec<String> = query.show.split(',').map(str::to_owned).collect();
        let mut open = match query.open.is_empty() {
            true => None,
            false => conversation::load(&sight, &query.open, &more)?,
        };
        let mut files = Vec::new();
        if let Some(open) = open.as_mut().filter(|_| !query.files.is_empty()) {
            open.with_files = true;
            files = handed::choose(&me.id, open, &query.files)?;
        }
        let view = Mail {
            frame: frame::load(me, &folders, &sight, shown, &keywords)?,
            place: place.name(),
            query: query.q.clone(),
            searched: searched::all(&me.id)?,
            marked: search::marked(&search::parse(&query.q)),
            unread: query.unread == "1",
            tabs,
            list,
            gone: !query.open.is_empty() && open.is_none(),
            open,
            compose: query.compose.clone(),
        };
        let answer = handed::give(show(&view)?, &files);
        Ok(answer.watch(boxes(&me.id), &["frame", "tabs", "list", "open"]))
    }

    #[get("/more")]
    fn more(query: Query<MailQuery>) -> Result<Answer> {
        let me = Me::load()?;
        mailbox::on_behalf_of(&me.id, || {
            let folders = Folders::load()?;
            let mut sight = Sight::load(&me, &folders)?;
            sight.prefs = Some(prefs::Prefs::from(&prefs::load(&me.id)?));
            data(&listed(&sight, &query, &Place::read(&query.r#in))?)
        })
    }

    #[post("/do")]
    fn act(deed: Json<Deed>) -> Result<Answer> {
        let me = Me::load()?;
        let folders = Folders::load()?;
        data(&Doer::new(&me, &folders, &deed)?.by_hand().run(&deed)?)
    }

    #[post("/everything")]
    fn everywhere(input: Json<AllInput>) -> Result<Answer> {
        let me = Me::load()?;
        let folders = Folders::load()?;
        data(&everything::run(&me, &folders, input.0)?)
    }

    #[post("/undo")]
    fn undo(undo: Json<Undo>) -> Result<Answer> {
        undo::take_back(&me()?.id, &Folders::load()?, &undo)?;
        Ok(done())
    }

    #[post("/empty")]
    fn empty(input: Json<EmptyInput>) -> Result<Answer> {
        let kind = match input.place.as_str() {
            "spam" => Kind::Spam,
            "trash" => Kind::Trash,
            _ => return Err(Error::not_found()),
        };
        let complete = deeds::empty(&Folders::load()?, kind)?;
        data(&Emptied { complete })
    }

    #[post("/searched")]
    fn keep_words(input: Json<SearchedInput>) -> Result<Answer> {
        data(&searched::keep(&me()?.id, &input.words)?)
    }

    #[delete("/searched")]
    fn forget_words() -> Result<Answer> {
        searched::forget(&me()?.id)?;
        Ok(done())
    }

    #[post("/index")]
    fn learn() -> Result<Answer> {
        data(&index::step()?)
    }

    #[post("/peek")]
    fn look_inside(input: Json<PeekInput>) -> Result<Answer> {
        data(&peek::read(&mailbox::part(&input.message, input.index)?)?)
    }

    #[get("/invitation")]
    fn invited(query: Query<PeekInput>) -> Result<Answer> {
        data(&invitation::read(&query.message, query.index)?)
    }

    #[post("/invitation")]
    fn respond(input: Json<RespondInput>) -> Result<Answer> {
        data(&invitation::respond(
            &input.message,
            input.index,
            &input.answer,
        )?)
    }

    #[post("/keep")]
    fn keep(input: Json<KeepInput>) -> Result<Answer> {
        let blob = mailbox::part(&input.message, input.index)?;
        acloud::files::create(&input.folder, &blob.name, &blob)?;
        Ok(done())
    }

    #[get("/original/{id}")]
    fn original(id: String) -> Result<Answer> {
        let letter = mailbox::letter(&id)?;
        let source = mailbox::source(&id)?;
        let view = Original::read(letter, &source)?;
        Ok(show(&view)?.file("source", &source, Presentation::Download))
    }
}
