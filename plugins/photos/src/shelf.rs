#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::sight::Seen;

    use crate::rights::{self, Role};
    use crate::{albums, timeline};

    #[data]
    struct Made {
        name: String,
        ids: Vec<i64>,
    }

    #[data]
    struct Name {
        name: String,
    }

    #[data]
    struct Pictures {
        ids: Vec<i64>,
    }

    #[data]
    struct Given {
        party: String,
        role: Role,
    }

    #[data]
    struct Asked {
        q: String,
    }

    #[post("/albums")]
    fn make(made: Json<Made>) -> Result<Answer> {
        let id = albums::make(&made.name, &made.ids)?;
        Ok(redirect(format!("/albums/{id}")))
    }

    #[get("/albums/{id}", read_only)]
    fn album(id: i64, seen: Query<Seen>) -> Result<Answer> {
        seen.on(format!("/albums/{id}"), |view| timeline::album(id, view))
    }

    #[put("/albums/{id}")]
    fn rename(id: i64, name: Json<Name>) -> Result<Answer> {
        albums::rename(id, &name.name)?;
        Ok(done())
    }

    #[delete("/albums/{id}")]
    fn remove(id: i64) -> Result<Answer> {
        albums::remove(id)?;
        Ok(redirect("/"))
    }

    #[post("/albums/{id}/pictures")]
    fn add(id: i64, pictures: Json<Pictures>) -> Result<Answer> {
        albums::add(id, &pictures.ids)?;
        Ok(done())
    }

    #[post("/albums/{id}/without")]
    fn without(id: i64, pictures: Json<Pictures>) -> Result<Answer> {
        albums::without(id, &pictures.ids)?;
        Ok(done())
    }

    #[post("/albums/{id}/leave")]
    fn leave(id: i64) -> Result<Answer> {
        albums::told_after(id, || rights::leave(id))?;
        Ok(redirect("/"))
    }

    #[get("/albums/{id}/shares", read_only)]
    fn shares(id: i64) -> Result<Answer> {
        data(&rights::shares(id)?)
    }

    #[get("/albums/{id}/folders", read_only)]
    fn folders(id: i64) -> Result<Answer> {
        data(&albums::folders(id)?)
    }

    #[post("/albums/{id}/shares")]
    fn give(id: i64, given: Json<Given>) -> Result<Answer> {
        albums::told_after(id, || rights::give(id, &given.party, given.role))?;
        Ok(done())
    }

    #[delete("/albums/{id}/shares/{share}")]
    fn take(id: i64, share: i64) -> Result<Answer> {
        albums::told_after(id, || rights::take(id, share))?;
        Ok(done())
    }

    #[get("/parties", read_only)]
    fn parties(asked: Query<Asked>) -> Result<Answer> {
        data(&rights::find(&asked.q)?)
    }
}
