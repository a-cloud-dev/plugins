#[acloud::pages]
mod handlers {
    use acloud::directory::PartyKind;
    use acloud::pages::{Answer, data, done, files, invalid, redirect, show};
    use acloud::prelude::*;

    use crate::access::Access;
    use crate::comments::{self, CommentInput};
    use crate::content;
    use crate::frame::{self, Frame};
    use crate::grants::{self, GrantInput};
    use crate::inputs::*;
    use crate::moves::{CopyInput, MoveInput};
    use crate::pages::PageInput;
    use crate::restrictions::{self, RestrictionInput};
    use crate::search::Filter;
    use crate::social::{self, Mark};
    use crate::spaces::{self, SpaceInput};
    use crate::templates::{self, TemplateInput};
    use crate::{
        attachments, details, home, import, moves, pages, planned, removal, search, tree, versions,
        views,
    };

    fn to_page(id: Id) -> Result<Answer> {
        Ok(redirect(format!("/pages/{id}")))
    }

    #[get("/", read_only)]
    fn overview() -> Result<Answer> {
        let access = Access::load()?;
        show(&views::Home {
            frame: Frame::plain(&access)?,
            visited: home::visited(&access, 8)?,
            starred: home::starred(&access, 20)?,
            updated: home::updated(&access, 6)?,
            drafts: home::drafts(&access, 8)?,
        })
    }

    #[get("/spaces", read_only)]
    fn all_spaces(query: Query<SpaceQuery>) -> Result<Answer> {
        let access = Access::load()?;
        show(&views::Spaces {
            frame: Frame::plain(&access)?,
            query: query.q.clone(),
            archived: query.archived,
            found: frame::spaces(&access, &query.q, query.archived)?,
        })
    }

    #[post("/spaces")]
    fn create_space(input: Json<SpaceInput>) -> Result<Answer> {
        let space = spaces::create(&me()?, &input)?;
        Ok(redirect(format!("/spaces/{}", space.key)))
    }

    #[post("/spaces/{key}/import")]
    fn import_pages(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?.id;
        import::markdown(&access, space, &files())?;
        Ok(redirect(format!("/spaces/{key}/pages")))
    }

    #[post("/personal")]
    fn personal_space() -> Result<Answer> {
        let space = spaces::personal(&me()?)?;
        Ok(redirect(format!("/spaces/{}", space.key)))
    }

    #[get("/spaces/{key}", read_only)]
    fn space(key: String) -> Result<Answer> {
        let space = frame::by_key(&Access::load()?, &key)?;
        match spaces::home_of(&space)? {
            Some(page) => to_page(page.id),
            None => Ok(redirect(format!("/spaces/{key}/pages"))),
        }
    }

    #[put("/spaces/{key}")]
    fn change_space(key: String, input: Json<SpaceInput>) -> Result<Answer> {
        let access = Access::load()?;
        spaces::update(&access, frame::by_key(&access, &key)?.id, &input)?;
        Ok(done())
    }

    #[delete("/spaces/{key}")]
    fn delete_space(key: String, input: Json<KeyInput>) -> Result<Answer> {
        let access = Access::load()?;
        spaces::delete(&access, frame::by_key(&access, &key)?.id, &input.key)?;
        Ok(redirect("/spaces"))
    }

    #[put("/spaces/{key}/archived")]
    fn archive_space(key: String, input: Json<On>) -> Result<Answer> {
        let access = Access::load()?;
        spaces::archive(&access, frame::by_key(&access, &key)?.id, input.on)?;
        Ok(done())
    }

    #[put("/spaces/{key}/marks/{mark}")]
    fn mark_space(key: String, mark: String, input: Json<On>) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        social::mark_space(&access, space.id, Mark::read(&mark)?, input.on)?;
        Ok(done())
    }

    #[get("/spaces/{key}/pages", read_only)]
    fn space_pages(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        let answer = show(&views::SpacePages {
            frame: Frame::in_space(&access, &space)?,
        })?;
        Ok(answer.watch(Subject::new("space", space.id), &["frame"]))
    }

    #[get("/spaces/{key}/templates", read_only)]
    fn space_templates(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        data(&templates::list(&access, space.id)?)
    }

    #[put("/spaces/{key}/templates/{id}")]
    fn rename_template(key: String, id: Id, input: Json<TemplateInput>) -> Result<Answer> {
        let access = Access::load()?;
        templates::rename(&access, frame::by_key(&access, &key)?.id, id, &input)?;
        Ok(done())
    }

    #[delete("/spaces/{key}/templates/{id}")]
    fn delete_template(key: String, id: Id) -> Result<Answer> {
        let access = Access::load()?;
        templates::delete(&access, frame::by_key(&access, &key)?.id, id)?;
        Ok(done())
    }

    #[get("/spaces/{key}/settings", read_only)]
    fn settings(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        show(&views::Settings {
            grants: grants::list(&access, space.id)?,
            templates: templates::custom(&access, space.id)?,
            frame: Frame::in_space(&access, &space)?,
        })
    }

    #[put("/spaces/{key}/grants")]
    fn grant(key: String, input: Json<GrantInput>) -> Result<Answer> {
        let access = Access::load()?;
        grants::set(&access, frame::by_key(&access, &key)?.id, &input)?;
        Ok(done())
    }

    #[get("/spaces/{key}/trash", read_only)]
    fn trash(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        show(&views::Trash {
            trashed: removal::list(&access, space.id, "trashed")?,
            archived: removal::list(&access, space.id, "archived")?,
            frame: Frame::in_space(&access, &space)?,
        })
    }

    #[get("/spaces/{key}/export")]
    fn exported_space(key: String, query: Query<PartQuery>) -> Result<Answer> {
        details::space_export(&key, query.part.parse().unwrap_or(1))
    }

    #[post("/pages")]
    fn create_page(input: Json<PageInput>) -> Result<Answer> {
        let page = pages::create(&Access::load()?, &input)?;
        Ok(redirect(format!("/pages/{page}/edit")))
    }

    #[get("/pages/{id}")]
    fn page(id: Id) -> Result<Answer> {
        views::page(&Access::load()?, id)
    }

    #[put("/pages/{id}/open")]
    fn open_branch(id: Id) -> Result<Answer> {
        data(&tree::open(&Access::load()?, id)?)
    }

    #[delete("/pages/{id}")]
    fn purge(id: Id) -> Result<Answer> {
        removal::purge(&Access::load()?, id)?;
        Ok(done())
    }

    #[get("/pages/{id}/edit", read_only)]
    fn edit(id: Id) -> Result<Answer> {
        views::edit(&Access::load()?, id)
    }

    #[put("/pages/{id}/draft")]
    fn save_draft(id: Id, input: Json<DraftInput>) -> Result<Answer> {
        let input = input.0;
        let access = Access::load()?;
        let saved_at = content::save_draft(&access, id, input, &files())?;
        data(&Saved { saved_at })
    }

    #[post("/pages/{id}/start")]
    fn use_template(id: Id, input: Json<TemplateChoice>) -> Result<Answer> {
        data(&pages::use_template(&Access::load()?, id, &input.template)?)
    }

    #[put("/pages/{id}/plan")]
    fn plan(id: Id, input: Json<PlanInput>) -> Result<Answer> {
        let input = input.0;
        planned::plan(&Access::load()?, id, input.at, &input.summary, input.quiet)?;
        Ok(redirect(format!("/pages/{id}/edit")))
    }

    #[delete("/pages/{id}/plan")]
    fn cancel_plan(id: Id) -> Result<Answer> {
        planned::cancel(&Access::load()?, id)?;
        Ok(redirect(format!("/pages/{id}/edit")))
    }

    #[delete("/pages/{id}/draft")]
    fn discard_draft(id: Id) -> Result<Answer> {
        match content::discard_draft(&Access::load()?, id)? {
            Some(page) => to_page(page),
            None => Ok(redirect("/")),
        }
    }

    #[post("/pages/{id}/publish")]
    fn publish(id: Id, input: Json<PublishInput>) -> Result<Answer> {
        let input = input.0;
        let access = Access::load()?;
        access.editable(id)?;
        attachments::adopt(&access, id, &input.doc, &files())?;
        match content::publish(&access, id, input) {
            Ok(_) => to_page(id),
            Err(error) if error.kind() == acloud::ErrorKind::Conflict => {
                Ok(invalid("version", error.message()))
            }
            Err(error) => Err(error),
        }
    }

    #[put("/pages/{id}/state")]
    fn set_state(id: Id, input: Json<StateInput>) -> Result<Answer> {
        removal::set_state(&Access::load()?, id, &input.state)?;
        Ok(done())
    }

    #[post("/pages/{id}/move")]
    fn move_page(id: Id, input: Json<MoveInput>) -> Result<Answer> {
        moves::move_page(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[post("/pages/{id}/copy")]
    fn copy_page(id: Id, input: Json<CopyInput>) -> Result<Answer> {
        to_page(moves::copy(&Access::load()?, id, &input)?)
    }

    #[put("/pages/{id}/look")]
    fn set_look(id: Id, input: Json<LookInput>) -> Result<Answer> {
        pages::set_look(&Access::load()?, id, &input.emoji, &input.cover)?;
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

    #[put("/pages/{id}/home")]
    fn set_home(id: Id) -> Result<Answer> {
        spaces::set_home(&Access::load()?, id)?;
        Ok(done())
    }

    #[get("/pages/{id}/restrictions", read_only)]
    fn page_restrictions(id: Id) -> Result<Answer> {
        data(&restrictions::list(&Access::load()?, id)?)
    }

    #[put("/pages/{id}/restrictions")]
    fn restrict(id: Id, input: Json<RestrictionInput>) -> Result<Answer> {
        restrictions::set(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[post("/pages/{id}/template")]
    fn save_template(id: Id, input: Json<TemplateInput>) -> Result<Answer> {
        templates::save(&Access::load()?, id, &input)?;
        Ok(done())
    }

    #[post("/pages/{id}/attachments")]
    fn attach(id: Id) -> Result<Answer> {
        attachments::attach(&Access::load()?, id, &files())?;
        Ok(done())
    }

    #[delete("/attachments/{id}")]
    fn delete_attachment(id: Id) -> Result<Answer> {
        attachments::delete(&Access::load()?, id)?;
        Ok(done())
    }

    #[get("/pages/{id}/history", read_only)]
    fn history(id: Id, query: Query<Compare>) -> Result<Answer> {
        details::history(&Access::load()?, id, (query.show, query.from, query.to))
    }

    #[post("/pages/{id}/versions/{number}/restore")]
    fn restore_version(id: Id, number: i32) -> Result<Answer> {
        versions::restore(&Access::load()?, id, number)?;
        to_page(id)
    }

    #[get("/pages/{id}/export")]
    fn export_page(id: Id) -> Result<Answer> {
        details::page_export(id)
    }

    #[post("/pages/{id}/comments")]
    fn comment(id: Id, input: Json<CommentInput>) -> Result<Answer> {
        comments::add(&Access::load()?, id, input.0)?;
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

    #[put("/comments/{id}/resolved")]
    fn resolve_comment(id: Id, input: Json<On>) -> Result<Answer> {
        comments::resolve(&Access::load()?, id, input.on)?;
        Ok(done())
    }

    #[get("/search", read_only)]
    fn find(filter: Query<Filter>) -> Result<Answer> {
        let access = Access::load()?;
        show(&views::Search {
            frame: Frame::plain(&access)?,
            place: search::place(&access, &filter),
            hits: search::search(&access, &filter)?,
            labels: social::known_labels(&access, None)?,
            editors: search::editors(&access)?,
            filter: filter.0,
        })
    }

    #[get("/find/pages", read_only)]
    fn find_pages(asked: Query<Asked>) -> Result<Answer> {
        data(&search::by_title(&Access::load()?, &asked.q)?)
    }

    #[get("/find/people", read_only)]
    fn find_people(asked: Query<Asked>) -> Result<Answer> {
        let found = acloud::directory::find(&asked.q, 20)?;
        let hits = found.into_iter().map(|party| PartyHit {
            kind: match party.kind {
                PartyKind::Group => "group",
                _ => "user",
            }
            .to_owned(),
            id: party.id,
            name: party.name,
        });
        data(&hits.collect::<Vec<_>>())
    }
}
