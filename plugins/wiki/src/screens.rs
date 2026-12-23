#[acloud::pages(with = [crate::exchange::handlers, crate::transfer::routes::handlers])]
mod handlers {
    use acloud::ErrorKind;
    use acloud::directory::PartyKind;
    use acloud::pages::{Answer, data, done, files, invalid, redirect, show};
    use acloud::prelude::*;

    use crate::access::Access;
    use crate::content;
    use crate::editing;
    use crate::feed::FeedInput;
    use crate::frame::{self, Frame};
    use crate::grants::{self, GrantInput};
    use crate::inputs::*;
    use crate::language::Speaker;
    use crate::moves::{CopyInput, MoveInput};
    use crate::pages::PageInput;
    use crate::restrictions::{self, RestrictionInput};
    use crate::search::Filter;
    use crate::social::{self, Mark};
    use crate::spaces::{self, SpaceInput};
    use crate::tasks::{self, TaskFilter};
    use crate::templates::{self, TemplateInput};
    use crate::{
        asking, attachments, blog, details, feed, moves, pages, planned, removal, search, tree,
        versions, views,
    };

    fn to_page(id: Id) -> Result<Answer> {
        Ok(redirect(format!("/pages/{id}")))
    }

    #[get("/", read_only)]
    fn overview(asked: Query<FeedInput>) -> Result<Answer> {
        show(&feed::overview(&Access::load()?, &asked.show)?)
    }

    #[put("/following/{person}")]
    fn follow(person: String, input: Json<On>) -> Result<Answer> {
        feed::follow(&Access::load()?, &person, input.on)?;
        Ok(done())
    }

    #[get("/tasks", read_only)]
    fn all_tasks(filter: Query<TaskFilter>) -> Result<Answer> {
        let access = Access::load()?;
        show(&views::Tasks {
            frame: Frame::plain(&access)?,
            tasks: tasks::list(&access, &filter, 200)?,
            people: tasks::people(&access)?,
            authors: tasks::authors(&access)?,
            labels: social::known_labels(&access, None)?,
            filter: filter.0,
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
        let space = spaces::create(&Speaker::me()?.speaking(&input.language), &input)?;
        Ok(redirect(format!("/spaces/{}", space.key)))
    }

    #[post("/personal")]
    fn personal_space(spoken: Json<Spoken>) -> Result<Answer> {
        let space = spaces::personal(&Speaker::me()?.speaking(&spoken.language))?;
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
        Ok(crate::live::with_tree(answer, space.id))
    }

    #[get("/spaces/{key}/blog", read_only)]
    fn space_blog(key: String, query: Query<Older>) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        let (posts, has_more) = blog::list(&access, space.id, query.older)?;
        let answer = show(&views::Blog {
            drafts: blog::drafts(&access, space.id)?,
            older: query.older,
            frame: Frame::in_space(&access, &space)?,
            posts,
            has_more,
        })?;
        Ok(crate::live::with_blog(answer, space.id))
    }

    #[get("/spaces/{key}/templates", read_only)]
    fn space_templates(key: String, spoken: Query<Spoken>) -> Result<Answer> {
        let access = Access::load()?.speaking(&spoken.language);
        let space = frame::by_key(&access, &key)?;
        data(&templates::list(&access, space.id)?)
    }

    #[get("/spaces/{key}/templates/{id}", read_only)]
    fn preview_template(key: String, id: String, spoken: Query<Spoken>) -> Result<Answer> {
        let access = Access::load()?.speaking(&spoken.language);
        let space = frame::by_key(&access, &key)?;
        data(&templates::preview(&access, space.id, &id)?)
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

    #[post("/pages")]
    fn create_page(input: Json<PageInput>) -> Result<Answer> {
        let page = pages::create(&Access::load()?, &input)?;
        Ok(redirect(format!("/pages/{page}/edit")))
    }

    #[get("/pages/{id}")]
    fn page(id: Id, query: Query<PageQuery>) -> Result<Answer> {
        let access = Access::load()?;
        match views::page(&access, id, query.comments) {
            Err(error) if error.kind() == ErrorKind::NotFound => asking::closed(&access, id),
            answer => answer,
        }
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

    #[get("/pages/{id}/edit")]
    fn edit(id: Id) -> Result<Answer> {
        match editing::show_page(&Access::load()?, id) {
            Err(error) if error.kind() == ErrorKind::Invalid => to_page(id),
            answer => answer,
        }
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
        let access = Access::load()?.speaking(&input.language);
        data(&pages::use_template(
            &access,
            id,
            (&input.template, &input.values),
        )?)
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

    #[get("/pages/{id}/history")]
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

    #[get("/search", read_only)]
    fn find(filter: Query<Filter>) -> Result<Answer> {
        let access = Access::load()?;
        let found = search::search(&access, &filter)?;
        show(&views::Search {
            frame: Frame::plain(&access)?,
            place: search::place(&access, &filter),
            hits: found.hits,
            few: found.few,
            labels: social::known_labels(&access, None)?,
            editors: search::editors(&access)?,
            filter: filter.0,
        })
    }

    #[get("/find/pages", read_only)]
    fn find_pages(asked: Query<Asked>) -> Result<Answer> {
        data(&search::by_title(&Access::load()?, &asked)?)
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
