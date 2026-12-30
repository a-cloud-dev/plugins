#[acloud::pages(part)]
pub mod kept {
    use crate::messenger::{self as chat, MembershipChange};
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::channels::{Talking, WantedRoom};
    use crate::context::caller;
    use crate::here::{self, Beat};
    use crate::lookout::{self, Looking};
    use crate::members::WantedSettings;
    use crate::people::WantedStatus;
    use crate::writing::Outcome;
    use crate::{alarm, channels, live, members, people, shelf, shelves};

    #[data]
    struct Invited {
        people: Vec<String>,
        #[serde(default)]
        name: String,
        #[serde(default)]
        key: String,
        #[serde(default)]
        past: bool,
        #[serde(default)]
        sealed: bool,
    }

    #[data]
    struct Person {
        person: String,
        #[serde(default)]
        role: String,
        #[serde(default)]
        welcome: bool,
    }

    #[data]
    struct Pinned {
        event: String,
        on: bool,
    }

    #[data]
    struct Linked {
        title: String,
        address: String,
    }

    #[data]
    struct Placed {
        starred: Option<bool>,
        hidden: Option<bool>,
        shelf: Option<Id>,
        #[serde(default)]
        moved: bool,
    }

    #[data]
    struct Named {
        name: String,
    }

    #[data]
    struct Loud {
        notify: String,
    }

    #[data]
    struct Moved {
        state: Option<String>,
        at: Option<Timestamp>,
    }

    #[data]
    struct Sought {
        text: String,
        #[serde(default)]
        own: bool,
    }

    #[data]
    struct Present {
        presence: String,
    }

    fn gone_to(room: &str) -> Result<Answer> {
        data(&Outcome {
            go: Some(format!("/c/{room}")),
            ..Outcome::default()
        })
    }

    #[post("/channels")]
    fn create(wanted: Json<WantedRoom>) -> Result<Answer> {
        let caller = caller()?;
        let room = channels::create(&caller, wanted.0)?;
        chat::even_out(&caller)?;
        live::inbox_changed(&caller.id)?;
        gone_to(&room)
    }

    #[post("/talk")]
    fn talk(wanted: Json<Invited>) -> Result<Answer> {
        let caller = caller()?;
        let wanted = Talking {
            people: wanted.0.people,
            name: wanted.0.name,
            key: wanted.0.key,
            asks: false,
            sealed: wanted.0.sealed,
        };
        let room = channels::talk_to(&caller, wanted)?;
        chat::even_out(&caller)?;
        live::inbox_changed(&caller.id)?;
        gone_to(&room)
    }

    #[post("/find-people")]
    fn find_people(sought: Json<Sought>) -> Result<Answer> {
        let caller = caller()?;
        if sought.own {
            return data(&people::anybody(&sought.text)?);
        }
        data(&people::find(&caller, &sought.text)?)
    }

    #[post("/c/{room}/join")]
    fn join(room: String) -> Result<Answer> {
        let caller = caller()?;
        channels::join(&caller, &room)?;
        live::inbox_changed(&caller.id)?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/c/{room}/leave")]
    fn leave(room: String) -> Result<Answer> {
        let caller = caller()?;
        chat::leave(&caller, &room)?;
        crate::calls::shut_out(&room, &caller.id)?;
        alarm::heard(&caller.id, std::slice::from_ref(&room))?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/c/{room}/wishes")]
    fn answer_wish(room: String, asked: Json<Person>) -> Result<Answer> {
        let caller = caller()?;
        channels::answer_wish(&caller, &room, &asked.person, asked.welcome)?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/c/{room}/invite")]
    fn invite(room: String, wanted: Json<Invited>) -> Result<Answer> {
        let caller = caller()?;
        let change = if wanted.past {
            MembershipChange::AddWithPast
        } else {
            MembershipChange::Add
        };
        members::invite(&caller, &room, &wanted.people, change)?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/c/{room}/find-members")]
    fn find_members(room: String, wanted: Json<Named>) -> Result<Answer> {
        data(&crate::roster::members_named(
            &caller()?,
            &room,
            &wanted.name,
        )?)
    }

    #[post("/c/{room}/expel")]
    fn expel(room: String, wanted: Json<Person>) -> Result<Answer> {
        let caller = caller()?;
        members::remove(&caller, &room, &wanted.person)?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/c/{room}/role")]
    fn role(room: String, wanted: Json<Person>) -> Result<Answer> {
        let caller = caller()?;
        members::set_role(&caller, &room, &wanted.person, &wanted.role)?;
        Ok(done())
    }

    #[post("/c/{room}/notify")]
    fn notify(room: String, wanted: Json<Loud>) -> Result<Answer> {
        members::set_notify(&caller()?, &room, &wanted.notify)?;
        Ok(done())
    }

    #[post("/c/{room}/settings")]
    fn settings(room: String, wanted: Json<WantedSettings>) -> Result<Answer> {
        let caller = caller()?;
        members::change(&caller, &room, wanted.0)?;
        Ok(done())
    }

    #[post("/c/{room}/pin")]
    fn pin(room: String, pinned: Json<Pinned>) -> Result<Answer> {
        members::pin(&caller()?, &room, &pinned.event, pinned.on)?;
        Ok(done())
    }

    #[post("/c/{room}/bookmarks")]
    fn bookmark(room: String, linked: Json<Linked>) -> Result<Answer> {
        let caller = caller()?;
        members::add_bookmark(&caller, &room, &linked.title, &linked.address)?;
        Ok(done())
    }

    #[delete("/c/{room}/bookmarks/{id}")]
    fn drop_bookmark(room: String, id: Id) -> Result<Answer> {
        let caller = caller()?;
        members::drop_bookmark(&caller, &room, id)?;
        Ok(done())
    }

    #[post("/c/{room}/place")]
    fn place(room: String, placed: Json<Placed>) -> Result<Answer> {
        let caller = caller()?;
        if let Some(on) = placed.starred {
            shelf::star(&caller, &room, on)?;
        }
        if let Some(on) = placed.hidden {
            shelf::hide(&caller, &room, on)?;
        }
        if placed.moved {
            shelf::into_shelf(&caller, &room, placed.shelf)?;
        }
        Ok(done())
    }

    #[post("/shelves")]
    fn add_shelf(named: Json<Named>) -> Result<Answer> {
        data(&shelves::add(&caller()?, &named.name)?)
    }

    #[post("/shelves/{id}")]
    fn rename_shelf(id: Id, named: Json<Named>) -> Result<Answer> {
        shelves::rename(&caller()?, id, &named.name)?;
        Ok(done())
    }

    #[delete("/shelves/{id}")]
    fn remove_shelf(id: Id) -> Result<Answer> {
        shelves::remove(&caller()?, id)?;
        Ok(done())
    }

    #[post("/later/{id}")]
    fn move_saved(id: Id, moved: Json<Moved>) -> Result<Answer> {
        let caller = caller()?;
        if let Some(at) = moved.at {
            shelf::remind_again(&caller, id, at)?;
        } else if let Some(state) = &moved.state {
            shelf::move_to(&caller, id, state)?;
        }
        Ok(done())
    }

    #[delete("/later/{id}")]
    fn drop_saved(id: Id) -> Result<Answer> {
        let caller = caller()?;
        shelf::drop_saved(&caller, id)?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/status")]
    fn status(wanted: Json<WantedStatus>) -> Result<Answer> {
        people::set_status(&caller()?, wanted.0)?;
        Ok(done())
    }

    #[post("/c/{room}/lookout")]
    fn look_out(room: String, looking: Json<Looking>) -> Result<Answer> {
        lookout::set(&caller()?, &room, looking.on)?;
        Ok(done())
    }

    #[post("/here")]
    fn beat(beat: Json<Beat>) -> Result<Answer> {
        here::listen(&caller()?, &beat)?;
        Ok(done())
    }

    #[post("/presence")]
    fn presence(wanted: Json<Present>) -> Result<Answer> {
        people::set_presence(&caller()?, &wanted.presence)?;
        Ok(done())
    }
}
