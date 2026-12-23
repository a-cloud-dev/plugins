#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::access::Access;
    use crate::asking::{self, AskInput};
    use crate::blog;
    use crate::comments::{self, CommentInput};
    use crate::digest;
    use crate::drafts;
    use crate::fills::{self, KeysInput};
    use crate::frame;
    use crate::inputs::{BodyInput, DayInput, LabelInput, On, ReactionInput};
    use crate::search::{self, Filter};
    use crate::social::{self, Mark};
    use crate::status::{self, Status};
    use crate::ticks::{self, TickInput};
    use crate::versions;

    #[get("/spaces/{key}/labels", read_only)]
    fn known_labels(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?.id;
        data(&social::known_labels(&access, Some(space))?)
    }

    #[get("/pages/{id}/blocks", read_only)]
    fn fill_blocks(id: Id, input: Query<KeysInput>) -> Result<Answer> {
        data(&fills::asked(&Access::load()?, id, &input.keys)?)
    }

    #[get("/search/forms", read_only)]
    fn other_forms(filter: Query<Filter>) -> Result<Answer> {
        data(&search::other_forms(&Access::load()?, &filter)?)
    }

    #[put("/daily")]
    fn set_daily(input: Json<On>) -> Result<Answer> {
        digest::set(&Access::load()?, input.on)?;
        Ok(done())
    }

    #[put("/pages/{id}/posted")]
    fn set_day(id: Id, input: Json<DayInput>) -> Result<Answer> {
        blog::set_day(&Access::load()?, id, input.at)?;
        Ok(done())
    }

    #[put("/pages/{id}/labels")]
    fn set_labels(id: Id, input: Json<LabelInput>) -> Result<Answer> {
        social::set_labels(&Access::load()?, id, &input.labels)?;
        Ok(done())
    }

    #[put("/pages/{id}/marks/{mark}")]
    fn mark_page(id: Id, mark: String, input: Json<On>) -> Result<Answer> {
        social::mark_page(&Access::load()?, id, Mark::read(&mark)?, input.on)?;
        Ok(done())
    }

    #[put("/pages/{id}/reaction")]
    fn react(id: Id, input: Json<ReactionInput>) -> Result<Answer> {
        social::react(&Access::load()?, id, &input.emoji, input.on)?;
        Ok(done())
    }

    #[post("/pages/{id}/comments")]
    fn comment(id: Id, input: Json<CommentInput>) -> Result<Answer> {
        comments::add(&Access::load()?, id, input.0)?;
        Ok(done())
    }

    #[put("/pages/{id}/status")]
    fn set_status(id: Id, input: Json<Status>) -> Result<Answer> {
        status::set(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[get("/spaces/{key}/statuses", read_only)]
    fn known_statuses(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?.id;
        data(&status::known(&access, space)?)
    }

    #[post("/pages/{id}/draft/back")]
    fn bring_back(id: Id) -> Result<Answer> {
        let access = Access::load()?;
        access.editable(id)?;
        drafts::bring_back(id, access.me())?;
        Ok(redirect(format!("/pages/{id}/edit")))
    }

    #[post("/pages/{id}/ask")]
    fn ask(id: Id, input: Json<AskInput>) -> Result<Answer> {
        asking::ask(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[put("/requests/{id}")]
    fn answer_request(id: Id, input: Json<On>) -> Result<Answer> {
        asking::answer(&Access::load()?, id, input.on)?;
        Ok(done())
    }

    #[put("/pages/{id}/tick")]
    fn tick(id: Id, input: Json<TickInput>) -> Result<Answer> {
        ticks::tick(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[put("/comments/{id}")]
    fn edit_comment(id: Id, input: Json<BodyInput>) -> Result<Answer> {
        comments::edit(&Access::load()?, id, input.0.body)?;
        Ok(done())
    }

    #[delete("/comments/{id}")]
    fn delete_comment(id: Id) -> Result<Answer> {
        comments::delete(&Access::load()?, id)?;
        Ok(done())
    }

    #[put("/comments/{id}/reaction")]
    fn react_to_comment(id: Id, input: Json<ReactionInput>) -> Result<Answer> {
        social::react_to_comment(&Access::load()?, id, &input.emoji, input.on)?;
        Ok(done())
    }

    #[delete("/pages/{id}/versions/{number}")]
    fn delete_version(id: Id, number: i32) -> Result<Answer> {
        versions::delete(&Access::load()?, id, number)?;
        Ok(redirect(format!("/pages/{id}/history")))
    }

    #[put("/comments/{id}/resolved")]
    fn resolve_comment(id: Id, input: Json<On>) -> Result<Answer> {
        comments::resolve(&Access::load()?, id, input.on)?;
        Ok(done())
    }
}
