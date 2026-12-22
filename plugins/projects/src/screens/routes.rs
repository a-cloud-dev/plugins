#[acloud::pages]
mod pages {
    use acloud::pages::{Answer, Presentation, data, done, redirect, show};
    use acloud::prelude::*;

    use crate::issue::create;
    use crate::issue::{attach, bulk, comments, links, movement, patch, watch, worklogs};
    use crate::planning::{board, releases, reports};
    use crate::project::config;
    use crate::project::directory::{self, resolve};
    use crate::project::{self, CreateProject, change, members};
    use crate::rules;
    use crate::screens::bodies::*;
    use crate::screens::tools::{self, Dashboard, ProjectIssues, ProjectReleases};
    use crate::screens::tools::{ProjectReports, ProjectRoadmap, Search, YourWork};
    use crate::screens::{Directory, ProjectBacklog, ProjectBoard, ProjectIssue};
    use crate::screens::{beside, frame, panel, planning, return_to};
    use crate::search::filters::{self, ShareInput};
    use crate::search::{self, run};
    use crate::transfer::{export, import};
    use crate::{dashboard, personal};

    #[get("/", read_only)]
    fn home() -> Result<Answer> {
        let work = personal::work()?;
        let names = tools::names_of(work.assigned.iter().chain(&work.recent))?;
        show(&YourWork {
            frame: frame()?,
            work,
            names,
        })
    }

    #[get("/search")]
    fn search_issues(query: Query<Asked>) -> Result<Answer> {
        let wanted = search::read(&query.q);
        let found = tools::found(&query.q, &wanted, query.offset)?;
        let screen = show(&Search {
            frame: frame()?,
            names: tools::names_of(&found.page.issues)?,
            found,
        })?;
        match query.export.as_str() {
            "" => Ok(screen),
            _ => Ok(screen.file(
                "issues.csv",
                &export::file(&wanted)?,
                Presentation::Download,
            )),
        }
    }

    #[get("/quick", read_only)]
    fn quick_search(query: Query<Words>) -> Result<Answer> {
        data(&run::quick(&query.q, 20)?)
    }

    #[get("/{project}/issues")]
    fn list_issues(project: String, query: Query<Asked>) -> Result<Answer> {
        let id = resolve(&project)?;
        let project = directory::view(id)?;
        let wanted = search::within(&project.key, &search::read(&query.q));
        let screen = show(&ProjectIssues {
            frame: frame()?,
            config: config::view(id)?,
            people: members::people_who_may(id, "", crate::access::Level::Member)?,
            found: tools::found(&query.q, &wanted, query.offset)?,
            panel: beside(id, &query.issue)?,
            project,
        })?;
        match query.export.as_str() {
            "" => Ok(screen),
            _ => Ok(screen.file(
                "issues.csv",
                &export::file(&wanted)?,
                Presentation::Download,
            )),
        }
    }

    #[get("/{project}/roadmap")]
    fn show_roadmap(project: String, query: Query<Open>) -> Result<Answer> {
        let id = resolve(&project)?;
        show(&ProjectRoadmap {
            frame: frame()?,
            project: directory::view(id)?,
            config: config::view(id)?,
            roadmap: board::roadmap(id)?,
            panel: beside(id, &query.issue)?,
        })
    }

    #[get("/{project}/releases", read_only)]
    fn show_releases(project: String) -> Result<Answer> {
        let id = resolve(&project)?;
        show(&ProjectReleases {
            frame: frame()?,
            project: directory::view(id)?,
            releases: releases::list(id)?,
        })
    }

    #[get("/{project}/reports", read_only)]
    fn show_reports(project: String, query: Query<Range>) -> Result<Answer> {
        let id = resolve(&project)?;
        let days = query.days.unwrap_or(30).clamp(7, 180);
        show(&ProjectReports {
            frame: frame()?,
            project: directory::view(id)?,
            report: reports::report(id, query.sprint, days)?,
            days,
        })
    }

    #[get("/{project}/settings", read_only)]
    fn show_settings(project: String) -> Result<Answer> {
        show(&tools::settings(resolve(&project)?)?)
    }

    #[get("/{project}/candidates", read_only)]
    fn find_members(project: String, query: Query<Words>) -> Result<Answer> {
        data(&members::candidates(resolve(&project)?, &query.q)?)
    }

    #[get("/dashboard", read_only)]
    fn show_dashboard() -> Result<Answer> {
        let gadgets = dashboard::list()?;
        show(&Dashboard {
            frame: frame()?,
            names: tools::names_of(gadgets.iter().flat_map(|g| &g.issues))?,
            gadgets,
        })
    }

    #[post("/dashboard/gadgets")]
    fn add_gadget(input: Json<GadgetBody>) -> Result<Answer> {
        dashboard::add(&input.gadget)?;
        return_to(&input.back)
    }

    #[delete("/dashboard/gadgets/{id}")]
    fn delete_gadget(id: i64, input: Json<Back>) -> Result<Answer> {
        dashboard::remove(id)?;
        return_to(&input.back)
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

    #[get("/filters/{id}/shares", read_only)]
    fn filter_shares(id: i64) -> Result<Answer> {
        data(&filters::shares(id)?)
    }

    #[get("/filters/{id}/candidates", read_only)]
    fn filter_candidates(id: i64, query: Query<Words>) -> Result<Answer> {
        filters::shares(id)?;
        data(&members::everyone(&query.q)?)
    }

    #[post("/filters/{id}/shares")]
    fn share_filter(id: i64, input: Json<ShareInput>) -> Result<Answer> {
        data(&filters::share(id, input.0)?)
    }

    #[delete("/filters/{id}/shares/{share}")]
    fn unshare_filter(id: i64, share: i64) -> Result<Answer> {
        data(&filters::unshare(id, share)?)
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

    #[delete("/rules/{id}")]
    fn delete_rule(id: i64, input: Json<Back>) -> Result<Answer> {
        rules::remove(id)?;
        return_to(&input.back)
    }

    #[get("/directory", read_only)]
    fn projects(query: Query<Listing>) -> Result<Answer> {
        let archived = query.archived == "true";
        show(&Directory {
            frame: frame()?,
            found: directory::list(&query.q, archived)?,
            q: query.q.clone(),
            archived,
        })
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
        let config = config::view(resolve(&project)?)?;
        data(&config.types)
    }

    #[get("/{project}/board")]
    fn show_board(project: String, query: Query<Open>) -> Result<Answer> {
        let id = resolve(&project)?;
        show(&ProjectBoard {
            frame: frame()?,
            project: directory::view(id)?,
            config: config::view(id)?,
            board: board::board(id)?,
            panel: beside(id, &query.issue)?,
        })
    }

    #[get("/{project}/issues/{key}")]
    fn show_issue(project: String, key: String) -> Result<Answer> {
        let id = resolve(&project)?;
        let open = panel(id, &key)?;
        let issue = open.detail.issue.id;
        let screen = show(&ProjectIssue {
            frame: frame()?,
            project: directory::view(id)?,
            panel: open,
        })?;
        attach::with_files(screen, issue)
    }

    #[get("/{project}/backlog")]
    fn backlog_of(project: String, query: Query<Open>) -> Result<Answer> {
        let id = resolve(&project)?;
        show(&ProjectBacklog {
            frame: frame()?,
            project: directory::view(id)?,
            config: config::view(id)?,
            backlog: board::backlog(id)?,
            panel: beside(id, &query.issue)?,
        })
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
        data(&Created {
            key: format!("{}-{}", made.project.key, made.issue.number),
        })
    }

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

    #[put("/issues/{id}/watch")]
    fn set_watching(id: i64, input: Json<Watching>) -> Result<Answer> {
        watch::set(id, input.watching)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/comments")]
    fn add_comment(id: i64, input: Json<CommentBody>) -> Result<Answer> {
        comments::add(id, &input.body)?;
        return_to(&input.back)
    }

    #[put("/comments/{id}")]
    fn edit_comment(id: i64, input: Json<CommentBody>) -> Result<Answer> {
        comments::edit(id, &input.body)?;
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

    #[post("/{project}/import")]
    fn import_file(project: String) -> Result<Answer> {
        let file = acloud::pages::files().into_iter().next();
        data(&import::from_file(resolve(&project)?, file)?)
    }

    #[delete("/worklogs/{id}")]
    fn delete_worklog(id: i64, input: Json<Back>) -> Result<Answer> {
        worklogs::remove(id)?;
        return_to(&input.back)
    }
}
