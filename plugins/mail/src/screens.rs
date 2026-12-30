#[acloud::pages(with = [crate::connected::pages::handlers, crate::keeping::handlers, crate::signing::pages::handlers, crate::upkeep::handlers, crate::writing::handlers])]
mod handlers {
    use acloud::pages::{Answer, Presentation, data, done, show};
    use acloud::prelude::*;

    use crate::category;
    use crate::connected;
    use crate::conversation;
    use crate::deeds::{self, Deed, Doer};
    use crate::everything;
    use crate::frame;
    use crate::handed;
    use crate::index;
    use crate::inputs::*;
    use crate::invitation;
    use crate::listing::{self, Listing, Sight};
    use crate::mailbox::{self, Folders, Kind};
    use crate::owner::Whose;
    use crate::peek;
    use crate::people::Me;
    use crate::places::Place;
    use crate::prefs;
    use crate::search;
    use crate::searched;
    use crate::snooze;
    use crate::store::{JUNK, TRASH};
    use crate::unanswered;
    use crate::undo::{self, Undo};
    use crate::views::{Mail, Original};
    use crate::wishes;

    fn listed(sight: &Sight<'_>, query: &MailQuery, place: &Place) -> Result<Listing> {
        let after = (!query.after.is_empty()).then_some(query.after.as_str());
        if !query.q.trim().is_empty() {
            return search::run(sight, &query.q, after);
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
    fn mail(whose: Query<Whose>, query: Query<MailQuery>) -> Result<Answer> {
        let _owner = whose.owner()?;
        connected::hurry(&acloud::me()?.id)?;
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
        let reminds = shown.reminders && place == Place::Inbox && query.q.is_empty();
        let waiting = reminds.then(|| unanswered::all(&folders, &keywords));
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
            kept: match place {
                Place::Trash => wishes::kept(&me.id, TRASH)?,
                Place::Spam => wishes::kept(&me.id, JUNK)?,
                _ => 0,
            },
            compose: query.compose.clone(),
            unanswered: waiting.transpose()?.unwrap_or_default(),
        };
        let answer = handed::give(show(&view)?, &files);
        frame::watched(
            answer,
            me,
            &["frame", "tabs", "list", "open", "kept", "unanswered"],
        )
    }

    #[get("/more")]
    fn more(whose: Query<Whose>, query: Query<MailQuery>) -> Result<Answer> {
        let _owner = whose.owner()?;
        let me = Me::load()?;
        mailbox::on_behalf_of(&me.id, || {
            let folders = Folders::load()?;
            let mut sight = Sight::load(&me, &folders)?;
            sight.prefs = Some(prefs::Prefs::from(&prefs::load(&me.id)?));
            data(&listed(&sight, &query, &Place::read(&query.r#in))?)
        })
    }

    #[post("/do")]
    fn act(whose: Query<Whose>, deed: Json<Deed>) -> Result<Answer> {
        let owner = whose.owner()?;
        let me = Me::load()?;
        let folders = Folders::load()?;
        let undo = Doer::new(&me, &folders, &deed)?.by_hand().run(&deed)?;
        wishes::follow(&owner.id, &undo)?;
        data(&undo)
    }

    #[post("/everything")]
    fn everywhere(whose: Query<Whose>, input: Json<AllInput>) -> Result<Answer> {
        let _owner = whose.owner()?;
        let me = Me::load()?;
        let folders = Folders::load()?;
        data(&everything::run(&me, &folders, input.0)?)
    }

    #[post("/undo")]
    fn undo(whose: Query<Whose>, undo: Json<Undo>) -> Result<Answer> {
        let owner = whose.owner()?;
        let undone = undo::take_back(&owner.id, &Folders::load()?, &undo)?;
        wishes::follow(&owner.id, &undo)?;
        data(&undone)
    }

    #[post("/empty")]
    fn empty(whose: Query<Whose>, input: Json<EmptyInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        let kind = match input.place.as_str() {
            "spam" => Kind::Spam,
            "trash" => Kind::Trash,
            _ => return Err(Error::not_found()),
        };
        let complete = deeds::empty(&owner.id, &Folders::load()?, kind)?;
        data(&Emptied { complete })
    }

    #[post("/searched")]
    fn keep_words(whose: Query<Whose>, input: Json<SearchedInput>) -> Result<Answer> {
        let owner = whose.owner()?;
        data(&searched::keep(&owner.id, &input.words)?)
    }

    #[delete("/searched")]
    fn forget_words(whose: Query<Whose>) -> Result<Answer> {
        let owner = whose.owner()?;
        searched::forget(&owner.id)?;
        Ok(done())
    }

    #[post("/index")]
    fn learn(whose: Query<Whose>) -> Result<Answer> {
        let _owner = whose.owner()?;
        data(&index::step()?)
    }

    #[post("/peek")]
    fn look_inside(whose: Query<Whose>, input: Json<PeekInput>) -> Result<Answer> {
        let _owner = whose.owner()?;
        data(&peek::read(&mailbox::part(&input.message, input.index)?)?)
    }

    #[get("/invitation")]
    fn invited(whose: Query<Whose>, query: Query<PeekInput>) -> Result<Answer> {
        let _owner = whose.owner()?;
        data(&invitation::read(&query.message, query.index)?)
    }

    #[post("/invitation")]
    fn respond(whose: Query<Whose>, input: Json<RespondInput>) -> Result<Answer> {
        let _owner = whose.owner()?;
        data(&invitation::respond(
            &input.message,
            input.index,
            &input.answer,
        )?)
    }

    #[get("/original/{id}")]
    fn original(whose: Query<Whose>, id: String) -> Result<Answer> {
        let owner = whose.owner()?;
        let letter = mailbox::letter(&id)?;
        let source = mailbox::source(&id)?;
        let view = Original::read(owner.id.clone(), letter, &source)?;
        Ok(show(&view)?.file("source", &source, Presentation::Download))
    }
}
