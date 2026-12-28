#[acloud::pages(part)]
pub mod handlers {
    use acloud::ErrorKind;
    use acloud::pages::{Answer, data, done, files, invalid, redirect};
    use acloud::prelude::*;

    use crate::access::Access;
    use crate::asking::{self, AskInput};
    use crate::blog;
    use crate::comments::{self, CommentInput};
    use crate::content;
    use crate::digest;
    use crate::drafts;
    use crate::excerpts::{self, SectionInput};
    use crate::fills::{self, KeysInput};
    use crate::frame;
    use crate::inputs::{
        BodyInput, CoverInput, DayInput, DraftInput, LabelInput, On, ReactionInput, RoomInput,
        RoomQuery, Saved, TogetherInput,
    };
    use crate::owners::{self, OwnerInput};
    use crate::pages;
    use crate::rooms;
    use crate::search::{self, Filter};
    use crate::several::{self, ChoiceInput, SeveralInput};
    use crate::sharing::{self, ShareInput};
    use crate::shortcuts::{self, Link, PlaceInput, ShortcutInput};
    use crate::social::{self, Mark};
    use crate::status::{self, Status};
    use crate::ticks::{self, TickInput};
    use crate::together;
    use crate::undoing::{self, Back};
    use crate::unseen;
    use crate::versions;
    use crate::watching::{self, WatchInput};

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

    #[get("/search/more", read_only)]
    fn more_hits(filter: Query<Filter>) -> Result<Answer> {
        data(&search::search(&Access::load()?, &filter)?)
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

    #[get("/pages/{id}/watchers", read_only)]
    fn watchers(id: Id) -> Result<Answer> {
        data(&watching::list(&Access::load()?, id)?)
    }

    #[put("/pages/{id}/watchers")]
    fn change_watcher(id: Id, input: Json<WatchInput>) -> Result<Answer> {
        watching::set(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[put("/pages/{id}/owner")]
    fn change_owner(id: Id, input: Json<OwnerInput>) -> Result<Answer> {
        owners::change(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[get("/pages/{id}/share/{person}", read_only)]
    fn share_door(id: Id, person: String) -> Result<Answer> {
        data(&sharing::door(&Access::load()?, id, &person)?)
    }

    #[get("/pages/{id}/share/groups/{group}", read_only)]
    fn group_door(id: Id, group: String) -> Result<Answer> {
        data(&sharing::group_door(&Access::load()?, id, &group)?)
    }

    #[get("/pages/{id}/unseen", read_only)]
    fn unseen_by(id: Id) -> Result<Answer> {
        data(&unseen::named(&Access::load()?, id)?)
    }

    #[post("/pages/{id}/share")]
    fn share_page(id: Id, input: Json<ShareInput>) -> Result<Answer> {
        sharing::share(&Access::load()?, id, input.0)?;
        Ok(done())
    }

    #[get("/spaces/{key}/pages", read_only)]
    fn space_pages(key: String, asked: Query<ChoiceInput>) -> Result<Answer> {
        several::screen(&Access::load()?, &key, asked.0)
    }

    #[post("/several")]
    fn change_several(input: Json<SeveralInput>) -> Result<Answer> {
        data(&several::change(&Access::load()?, &input)?)
    }

    #[post("/several/back")]
    fn take_several_back(input: Json<Back>) -> Result<Answer> {
        undoing::take_back(&Access::load()?, &input)?;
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
        social::react(&Access::load()?, id, &input.sign, input.given)?;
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

    #[get("/pages/{id}/excerpt", read_only)]
    fn excerpt(id: Id) -> Result<Answer> {
        data(&excerpts::sections(&Access::load()?, id)?)
    }

    #[put("/pages/{id}/excerpt")]
    fn set_excerpt(id: Id, input: Json<SectionInput>) -> Result<Answer> {
        excerpts::set(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[put("/spaces/{key}/shortcuts/{page}")]
    fn set_shortcut(key: String, page: Id, input: Json<ShortcutInput>) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?.id;
        shortcuts::set(&access, space, page, &input)?;
        Ok(done())
    }

    #[post("/spaces/{key}/links")]
    fn add_link(key: String, input: Json<Link>) -> Result<Answer> {
        let access = Access::load()?;
        shortcuts::add_link(&access, frame::by_key(&access, &key)?.id, &input)?;
        Ok(done())
    }

    #[put("/spaces/{key}/links/{id}")]
    fn place_link(key: String, id: Id, input: Json<PlaceInput>) -> Result<Answer> {
        let access = Access::load()?;
        shortcuts::place(&access, frame::by_key(&access, &key)?.id, id, &input)?;
        Ok(done())
    }

    #[delete("/spaces/{key}/links/{id}")]
    fn remove_link(key: String, id: Id) -> Result<Answer> {
        let access = Access::load()?;
        shortcuts::remove(&access, frame::by_key(&access, &key)?.id, id)?;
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
        drafts::bring_back(id, drafts::thrown_by(id, access.me())?)?;
        rooms::close(id)?;
        Ok(redirect(format!("/pages/{id}/edit")))
    }

    #[put("/pages/{id}/draft")]
    fn save_draft(id: Id, input: Json<DraftInput>) -> Result<Answer> {
        let input = input.0;
        let access = Access::load()?;
        match content::save_draft(&access, id, input, &files()) {
            Ok(saved_at) => data(&Saved { saved_at }),
            Err(error) if error.kind() == ErrorKind::Conflict => {
                Ok(invalid("newer", error.message()))
            }
            Err(error) => Err(error),
        }
    }

    #[put("/pages/{id}/room")]
    fn save_together(id: Id, input: Json<TogetherInput>) -> Result<Answer> {
        let saved_at = together::save(&Access::load()?, id, input.0, &files())?;
        data(&Saved { saved_at })
    }

    #[post("/pages/{id}/room/here")]
    fn stay(id: Id, input: Json<RoomQuery>) -> Result<Answer> {
        together::stay(&Access::load()?, id, input.room)?;
        Ok(done())
    }

    #[put("/pages/{id}/cover")]
    fn move_cover(id: Id, input: Json<CoverInput>) -> Result<Answer> {
        pages::move_cover(&Access::load()?, id, input.at)?;
        Ok(done())
    }

    #[post("/pages/{id}/cover")]
    fn hang_cover(id: Id) -> Result<Answer> {
        pages::hang_cover(&Access::load()?, id, &files())?;
        Ok(done())
    }

    #[post("/pages/{id}/room/leave")]
    fn leave(id: Id, input: Json<RoomQuery>) -> Result<Answer> {
        together::leave(&Access::load()?, id, input.room)?;
        Ok(done())
    }

    #[get("/pages/{id}/room", read_only)]
    fn reached(id: Id, input: Query<RoomQuery>) -> Result<Answer> {
        data(&together::reached(&Access::load()?, id, input.room)?)
    }

    #[post("/pages/{id}/room/publish")]
    fn publish_together(id: Id, input: Json<RoomInput>) -> Result<Answer> {
        together::publish(&Access::load()?, id, &input)
    }

    #[delete("/pages/{id}/room/draft")]
    fn discard_together(id: Id) -> Result<Answer> {
        together::discard(&Access::load()?, id)
    }

    #[delete("/pages/{id}/draft/old")]
    fn forget_old_draft(id: Id) -> Result<Answer> {
        let access = Access::load()?;
        if access.editable(id)?.page.published.is_some() {
            drafts::clear(id, access.me())?;
        }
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

    #[post("/comments/{id}/back")]
    fn bring_comment_back(id: Id) -> Result<Answer> {
        comments::bring_back(&Access::load()?, id)?;
        Ok(done())
    }

    #[put("/comments/{id}/reaction")]
    fn react_to_comment(id: Id, input: Json<ReactionInput>) -> Result<Answer> {
        social::react_to_comment(&Access::load()?, id, &input.sign, input.given)?;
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
