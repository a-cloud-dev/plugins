#[acloud::pages(with = [issues, crate::screens::plan::pages, crate::screens::ahead::pages, crate::screens::forms::pages, crate::screens::teams::pages, crate::screens::code::pages, crate::screens::release::pages])]
mod pages {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::dashboard;
    use crate::issue::bulk;
    use crate::issue::create;
    use crate::once;
    use crate::planning::setup;
    use crate::project::directory::resolve;
    use crate::project::{self, CreateProject, change, members};
    use crate::quiet::{self, Choices};
    use crate::rules;
    use crate::screens::bodies::*;
    use crate::screens::shown;
    use crate::screens::{planning, return_to};
    use crate::search::filters;
    use crate::search::run;
    use crate::shares::{self, ShareInput};
    use crate::transfer::import::{self, ImportPart};

    #[get("/", read_only)]
    fn home() -> Result<Answer> {
        once::during(shown::home)
    }

    #[get("/search")]
    fn search_issues(query: Query<Asked>) -> Result<Answer> {
        once::during(|| shown::search_issues(&query))
    }

    #[get("/quick", read_only)]
    fn quick_search(query: Query<Words>) -> Result<Answer> {
        data(&run::quick(&query.q, 20)?)
    }

    #[get("/{project}/issues")]
    fn list_issues(project: String, query: Query<Asked>) -> Result<Answer> {
        once::during(|| shown::list_issues(&project, &query))
    }

    #[get("/{project}/roadmap")]
    fn show_roadmap(project: String, query: Query<Open>) -> Result<Answer> {
        once::during(|| shown::show_roadmap(&project, &query))
    }

    #[get("/{project}/releases", read_only)]
    fn show_releases(project: String) -> Result<Answer> {
        once::during(|| shown::show_releases(&project))
    }

    #[get("/{project}/reports", read_only)]
    fn show_reports(project: String, query: Query<Range>) -> Result<Answer> {
        once::during(|| shown::show_reports(&project, &query))
    }

    #[get("/{project}/settings", read_only)]
    fn show_settings(project: String) -> Result<Answer> {
        once::during(|| shown::show_settings(&project))
    }

    #[get("/{project}/candidates", read_only)]
    fn find_members(project: String, query: Query<Words>) -> Result<Answer> {
        data(&members::candidates(resolve(&project)?, &query.q)?)
    }

    #[get("/{project}/people", read_only)]
    fn find_people(project: String, query: Query<Words>) -> Result<Answer> {
        data(&members::mentionable(resolve(&project)?, &query.q)?)
    }

    #[get("/dashboard", read_only)]
    fn show_dashboard(query: Query<DashboardOpen>) -> Result<Answer> {
        once::during(|| shown::show_dashboard(query.id, query.wall))
    }

    #[post("/dashboard")]
    fn change_dashboard(input: Json<DashboardBody>) -> Result<Answer> {
        let DashboardBody { change, back } = input.0;
        match dashboard::change::apply(change)? {
            Some(id) => return_to(&format!("/dashboard?id={id}")),
            None => return_to(&back),
        }
    }

    #[get("/quiet", read_only)]
    fn show_quiet() -> Result<Answer> {
        data(&quiet::mine()?)
    }

    #[put("/quiet")]
    fn change_quiet(input: Json<Choices>) -> Result<Answer> {
        data(&quiet::choose(&input)?)
    }

    #[post("/bulk")]
    fn change_many(input: Json<BulkBody>) -> Result<Answer> {
        data(&bulk::run(&input.bulk)?)
    }

    #[post("/filters")]
    fn create_filter(input: Json<FilterBody>) -> Result<Answer> {
        data(&filters::create(&input.filter)?)
    }

    #[put("/filters/{id}")]
    fn update_filter(id: i64, input: Json<FilterBody>) -> Result<Answer> {
        data(&filters::update(id, &input.filter)?)
    }

    #[delete("/filters/{id}")]
    fn delete_filter(id: i64) -> Result<Answer> {
        filters::remove(id)?;
        Ok(done())
    }

    #[get("/shares/{kind}/{id}", read_only)]
    fn show_shares(kind: String, id: i64) -> Result<Answer> {
        data(&shares::list(&kind, id)?)
    }

    #[get("/shares/{kind}/{id}/candidates", read_only)]
    fn share_candidates(kind: String, id: i64, query: Query<Words>) -> Result<Answer> {
        shares::list(&kind, id)?;
        data(&members::everyone(&query.q)?)
    }

    #[post("/shares/{kind}/{id}")]
    fn add_share(kind: String, id: i64, input: Json<ShareInput>) -> Result<Answer> {
        data(&shares::add(&kind, id, input.0)?)
    }

    #[delete("/shares/{kind}/{id}/{share}")]
    fn drop_share(kind: String, id: i64, share: i64) -> Result<Answer> {
        data(&shares::drop(&kind, id, share)?)
    }

    #[post("/{project}/config")]
    fn change_config(project: String, input: Json<ChangeBody>) -> Result<Answer> {
        let ChangeBody { change, back } = input.0;
        change::apply(resolve(&project)?, change)?;
        return_to(&back)
    }

    #[put("/projects/{project}")]
    fn update_project(project: String, input: Json<ProjectBody>) -> Result<Answer> {
        let ProjectBody { project: to, back } = input.0;
        project::update(resolve(&project)?, to)?;
        return_to(&back)
    }

    #[delete("/projects/{project}")]
    fn delete_project(project: String) -> Result<Answer> {
        project::remove(resolve(&project)?)?;
        Ok(redirect("/directory"))
    }

    #[put("/{project}/members")]
    fn set_member(project: String, input: Json<MemberBody>) -> Result<Answer> {
        let MemberBody { member, back } = input.0;
        members::set(resolve(&project)?, member)?;
        return_to(&back)
    }

    #[delete("/{project}/members/{member}")]
    fn remove_member(project: String, member: i64, input: Json<Back>) -> Result<Answer> {
        members::remove(resolve(&project)?, member)?;
        return_to(&input.back)
    }

    #[post("/{project}/rules")]
    fn add_rule(project: String, input: Json<RuleBody>) -> Result<Answer> {
        rules::add(resolve(&project)?, &input.rule)?;
        return_to(&input.back)
    }

    #[put("/rules/{id}")]
    fn change_rule(id: i64, input: Json<RuleBody>) -> Result<Answer> {
        rules::change(id, &input.rule)?;
        return_to(&input.back)
    }

    #[delete("/rules/{id}")]
    fn delete_rule(id: i64, input: Json<Back>) -> Result<Answer> {
        rules::remove(id)?;
        return_to(&input.back)
    }

    #[get("/directory", read_only)]
    fn projects(query: Query<Listing>) -> Result<Answer> {
        once::during(|| shown::projects(&query))
    }

    #[post("/projects")]
    fn create_project(input: Json<CreateProject>) -> Result<Answer> {
        let made = project::create(input.0)?;
        let tab = if made.kind == "scrum" {
            "backlog"
        } else {
            "board"
        };
        Ok(redirect(format!("/{}/{tab}", made.key)))
    }

    #[get("/options/{project}", read_only)]
    fn create_options(project: String) -> Result<Answer> {
        once::during(|| shown::create_options(&project))
    }

    #[get("/{project}/board")]
    fn show_board(project: String, query: Query<BoardOpen>) -> Result<Answer> {
        once::during(|| shown::show_board(&project, &query))
    }

    #[get("/{project}/boards/{id}")]
    fn show_board_setup(project: String, id: i64) -> Result<Answer> {
        once::during(|| shown::board_setup(&project, id))
    }

    #[post("/{project}/boards")]
    fn add_board(project: String, input: Json<BoardBody>) -> Result<Answer> {
        let made = setup::add(resolve(&project)?, input.0.board)?;
        data(&BoardMade { id: made.id })
    }

    #[put("/{project}/boards/{id}")]
    fn save_board(project: String, id: i64, input: Json<BoardBody>) -> Result<Answer> {
        let BoardBody { board, back } = input.0;
        setup::save(resolve(&project)?, id, board)?;
        return_to(&back)
    }

    #[delete("/{project}/boards/{id}")]
    fn remove_board(project: String, id: i64, input: Json<Back>) -> Result<Answer> {
        setup::remove(resolve(&project)?, id)?;
        return_to(&input.back)
    }

    #[get("/{project}/backlog")]
    fn backlog_of(project: String, query: Query<BacklogOpen>) -> Result<Answer> {
        once::during(|| shown::backlog_of(&project, &query))
    }

    #[post("/{project}/sprints")]
    fn change_sprint(project: String, input: Json<SprintBody>) -> Result<Answer> {
        let SprintBody { sprint, back } = input.0;
        planning::sprint(resolve(&project)?, sprint)?;
        return_to(&back)
    }

    #[put("/projects/{project}/star")]
    fn star(project: String, input: Json<Starred>) -> Result<Answer> {
        project::star(resolve(&project)?, input.starred)?;
        return_to(&input.back)
    }

    #[post("/{project}/issues")]
    fn create_issue(project: String, input: Json<NewIssueBody>) -> Result<Answer> {
        let made = create::create(resolve(&project)?, &input.issue)?;
        data(&created(&made))
    }

    #[post("/{project}/import/columns")]
    fn import_columns(project: String, part: Json<ImportPart>) -> Result<Answer> {
        let file = acloud::pages::files().into_iter().next();
        data(&import::columns_of(resolve(&project)?, file, &part)?)
    }

    #[post("/{project}/import")]
    fn import_file(project: String, part: Json<ImportPart>) -> Result<Answer> {
        let file = acloud::pages::files().into_iter().next();
        data(&import::from_file(resolve(&project)?, file, &part)?)
    }
}

#[acloud::pages(part)]
pub mod issues {
    use acloud::pages::{Answer, data};
    use acloud::prelude::*;

    use crate::issue::copy::{self, CopyInput};
    use crate::issue::relocate::{self, RelocateInput};
    use crate::issue::{
        attach, bulk, comments, links, movement, patch, picks, reactions, votes, watch, worklogs,
    };
    use crate::screens::bodies::*;
    use crate::screens::return_to;

    #[post("/issues/{id}/move")]
    fn move_issue(id: i64, input: Json<MoveBody>) -> Result<Answer> {
        movement::move_issue(id, &input.to)?;
        return_to(&input.back)
    }

    #[patch("/issues/{id}")]
    fn change_issue(id: i64, input: Json<PatchBody>) -> Result<Answer> {
        patch::update(id, &input.patch)?;
        return_to(&input.back)
    }

    #[delete("/issues/{id}")]
    fn delete_issue(id: i64, input: Json<Back>) -> Result<Answer> {
        bulk::delete(id)?;
        return_to(&input.back)
    }

    #[get("/issues/{id}/picks", read_only)]
    fn show_picks(id: i64) -> Result<Answer> {
        data(&picks::of(id)?)
    }

    #[put("/issues/{id}/watch")]
    fn set_watching(id: i64, input: Json<Watching>) -> Result<Answer> {
        watch::set(id, input.person.as_deref(), input.watching)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/comments")]
    fn add_comment(id: i64, input: Json<CommentBody>) -> Result<Answer> {
        comments::add(id, &input.body, input.audience)?;
        return_to(&input.back)
    }

    #[put("/comments/{id}")]
    fn edit_comment(id: i64, input: Json<CommentBody>) -> Result<Answer> {
        comments::edit(id, &input.body)?;
        return_to(&input.back)
    }

    #[post("/comments/{id}/answers")]
    fn answer_comment(id: i64, input: Json<CommentBody>) -> Result<Answer> {
        comments::answer(id, &input.body, input.audience)?;
        return_to(&input.back)
    }

    #[put("/comments/{id}/reaction")]
    fn react_to_comment(id: i64, input: Json<Reacting>) -> Result<Answer> {
        reactions::set(id, &input.sign, input.given)?;
        return_to(&input.back)
    }

    #[delete("/comments/{id}")]
    fn delete_comment(id: i64, input: Json<Back>) -> Result<Answer> {
        comments::remove(id)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/links")]
    fn add_link(id: i64, input: Json<LinkBody>) -> Result<Answer> {
        links::add(id, &input.issue, &input.kind)?;
        return_to(&input.back)
    }

    #[delete("/links/{id}")]
    fn delete_link(id: i64, input: Json<Back>) -> Result<Answer> {
        links::remove(id)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/attachments")]
    fn add_attachment(id: i64, input: Json<Back>) -> Result<Answer> {
        attach::attach(id, acloud::pages::files())?;
        return_to(&input.back)
    }

    #[delete("/attachments/{id}")]
    fn delete_attachment(id: i64, input: Json<Back>) -> Result<Answer> {
        attach::detach(id)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/worklogs")]
    fn add_worklog(id: i64, input: Json<WorklogBody>) -> Result<Answer> {
        worklogs::add(id, &input.entry)?;
        return_to(&input.back)
    }

    #[delete("/worklogs/{id}")]
    fn delete_worklog(id: i64, input: Json<Back>) -> Result<Answer> {
        worklogs::remove(id)?;
        return_to(&input.back)
    }

    #[put("/issues/{id}/vote")]
    fn set_voting(id: i64, input: Json<Voting>) -> Result<Answer> {
        votes::set(id, input.voted)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/copy")]
    fn copy_issue(id: i64, input: Json<CopyInput>) -> Result<Answer> {
        data(&created(&copy::run(id, &input)?))
    }

    #[post("/issues/{id}/project")]
    fn relocate_issue(id: i64, input: Json<RelocateInput>) -> Result<Answer> {
        data(&created(&relocate::run(id, &input)?))
    }
}
