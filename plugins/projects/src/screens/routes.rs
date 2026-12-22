#[acloud::pages]
mod pages {
    use acloud::pages::{Answer, data, redirect, show};
    use acloud::prelude::*;

    use crate::issue::create;
    use crate::issue::{attach, bulk, comments, links, movement, patch, watch, worklogs};
    use crate::planning::board;
    use crate::project::config;
    use crate::project::directory::{self, resolve};
    use crate::project::{self, CreateProject};
    use crate::screens::bodies::*;
    use crate::screens::{Directory, ProjectBacklog, ProjectBoard, ProjectIssue};
    use crate::screens::{frame, panel, planning, return_to};
    use crate::transfer::import;

    #[get("/", read_only)]
    fn home() -> Result<Answer> {
        Ok(redirect("/directory"))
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
        let open = match query.issue.as_str() {
            "" => None,
            key => Some(panel(id, key)?),
        };
        show(&ProjectBoard {
            frame: frame()?,
            project: directory::view(id)?,
            config: config::view(id)?,
            board: board::board(id)?,
            panel: open,
        })
    }

    #[get("/{project}/issues/{key}")]
    fn show_issue(project: String, key: String) -> Result<Answer> {
        let id = resolve(&project)?;
        let open = panel(id, &key)?;
        show(&ProjectIssue {
            frame: frame()?,
            project: directory::view(id)?,
            panel: open,
        })
    }

    #[get("/{project}/backlog", read_only)]
    fn backlog_of(project: String, query: Query<Open>) -> Result<Answer> {
        let id = resolve(&project)?;
        let open = query.0.issue;
        show(&ProjectBacklog {
            frame: frame()?,
            project: directory::view(id)?,
            config: config::view(id)?,
            backlog: board::backlog(id)?,
            panel: (!open.is_empty()).then(|| panel(id, &open)).transpose()?,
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
    fn add_attachment(id: i64, input: Json<FileBody>) -> Result<Answer> {
        attach::attach(id, &input.0.file.to_string())?;
        return_to(&input.0.back)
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
