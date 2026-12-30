#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, done, redirect};
    use acloud::prelude::*;

    use crate::sight::Seen;

    use crate::{FACES, consent, knowledge, parts, people, timeline};

    #[data]
    struct Name {
        name: String,
    }

    #[data]
    struct Joined {
        other: i64,
    }

    #[data]
    struct Hidden {
        on: bool,
    }

    #[data]
    struct Pictures {
        ids: Vec<i64>,
    }

    #[data]
    struct Answered {
        one: i64,
        other: i64,
        same: bool,
    }

    #[get("/people", read_only)]
    fn people() -> Result<Answer> {
        people::screen(false)
    }

    #[get("/people/everybody", read_only)]
    fn everybody() -> Result<Answer> {
        people::screen(true)
    }

    #[get("/people/{id}", read_only)]
    fn person(id: i64, seen: Query<Seen>) -> Result<Answer> {
        seen.on(format!("/people/{id}"), |view| timeline::person(id, view))
    }

    #[post("/people/knowledge")]
    fn learn() -> Result<Answer> {
        for file in acloud::pages::files() {
            knowledge::take(&file)?;
        }
        parts::tell(FACES, "")?;
        Ok(done())
    }

    #[post("/people/on")]
    fn on() -> Result<Answer> {
        consent::give()?;
        parts::tell(FACES, "")?;
        Ok(redirect("/people"))
    }

    #[post("/people/off")]
    fn off() -> Result<Answer> {
        consent::take_back(&me()?.id)?;
        Ok(redirect("/people"))
    }

    #[post("/people/same")]
    fn same(answered: Json<Answered>) -> Result<Answer> {
        let Answered { one, other, same } = answered.0;
        if same {
            people::join(one, other)?;
        } else {
            people::apart(one, other)?;
        }
        Ok(done())
    }

    #[post("/people/{id}/name")]
    fn name(id: i64, name: Json<Name>) -> Result<Answer> {
        people::name(id, &name.name)?;
        Ok(done())
    }

    #[post("/people/{id}/join")]
    fn join(id: i64, joined: Json<Joined>) -> Result<Answer> {
        people::join(id, joined.other)?;
        Ok(done())
    }

    #[post("/people/{id}/hide")]
    fn hide(id: i64, hidden: Json<Hidden>) -> Result<Answer> {
        people::hide(id, hidden.on)?;
        Ok(redirect("/people"))
    }

    #[post("/people/{id}/without")]
    fn without(id: i64, pictures: Json<Pictures>) -> Result<Answer> {
        people::without(id, &pictures.ids)?;
        Ok(done())
    }
}
