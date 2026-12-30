#[acloud::pages]
mod handlers {
    use acloud::blobs::Blob;
    use acloud::pages::{Answer, Presentation, data, done, files, invalid, redirect, show, wants};
    use acloud::prelude::*;

    use crate::access::{Role, any, current};
    use crate::asked::{
        At, Before, FolderInput, FromFiles, KeepInput, LabelInput, NewInput, On, Own, OwnerInput,
        PartQuery, PathInput, PdfInput, RestoreInput, SaveInput, ShareInput, TagsInput, TextQuery,
        Words,
    };
    use crate::entries::{self, Holds};
    use crate::history::Late;
    use crate::language::refuse;
    use crate::long::{self, Place};
    use crate::people::{self, wrote};
    use crate::projects::{self, ProjectInput};
    use crate::remarks::{self, RemarkInput, StateInput};
    use crate::tables::Project;
    use crate::views::{Desk, Open, Past, Projects};
    use crate::{changes, doi, drive, history, links, notify, room, shelf, taking};

    fn to(project: &Project) -> Answer {
        redirect(format!("/projects/{}", project.id))
    }

    fn brought(project: &Project, left_out: usize) -> Answer {
        if left_out == 0 {
            return to(project);
        }
        redirect(format!("/projects/{}?left={left_out}", project.id))
    }

    fn changing(id: Id) -> Result<Project> {
        let project = current(id, Role::Edit)?.project;
        history::before_change(&project)?;
        Ok(project)
    }

    #[get("/", read_only)]
    fn overview(asked: Query<Words>) -> Result<Answer> {
        show(&Projects {
            projects: projects::list(&asked.q)?,
            query: asked.0.q,
        })
    }

    #[post("/projects")]
    fn create(input: Json<NewInput>) -> Result<Answer> {
        Ok(to(&projects::from_template(&input.title, &input.template)?))
    }

    #[post("/projects/zip")]
    fn bring() -> Result<Answer> {
        let blob = files().into_iter().next();
        let blob = blob.ok_or_else(|| refuse("Choose a zip file", "Wähle eine Zip-Datei"))?;
        let used = blob.id.clone();
        let (project, left_out) = projects::from_zip(blob)?;
        acloud::blobs::release(&used)?;
        Ok(brought(&project, left_out))
    }

    #[post("/projects/from-files")]
    fn begin_from_files(input: Json<FromFiles>) -> Result<Answer> {
        let (project, left_out) = drive::begin(&input.file)?;
        Ok(brought(&project, left_out))
    }

    #[get("/open/{file}", read_only)]
    fn open(file: String) -> Result<Answer> {
        show(&Open {
            name: drive::name_of(&file)?,
            file,
        })
    }

    #[get("/projects/{id}", read_only)]
    fn desk(id: Id, asked: Query<At>) -> Result<Answer> {
        let held = any(id, Role::View)?;
        let mut entries = entries::list(id)?;
        let mut linked = Vec::new();
        links::show(&mut entries, |key, file| {
            linked.push((key.to_owned(), file.to_owned()));
        })?;
        let blobs: Vec<String> = entries
            .iter()
            .filter(|entry| entry.kind == "file")
            .filter_map(|entry| entry.blob.clone())
            .collect();
        let is_asked = held.role == Role::Owner && wants("sharing");
        let sharing = is_asked.then(|| people::sharing(&held)).transpose()?;
        let kept_pdf = drive::kept(&held)?;
        let past = asked.past.map(|version| changes::blobs_in(id, version));
        let past = past.transpose()?.unwrap_or_default();
        let mut answer = show(&Desk {
            id,
            sharing,
            entries,
            remarks: remarks::list(id)?,
            role: held.role,
            me: held.me,
            trashed: held.project.trashed_at.is_some(),
            title: held.project.title,
            main: held.project.main,
            program: held.project.program,
            language: held.project.language,
            saved: held.project.saved,
            left_out: asked.left,
            has_doi: doi::is_on()?,
            is_template: held.project.is_template == Some(true),
            file: asked.file,
            remark: asked.remark,
            kept_pdf,
            is_rich: shelf::is_rich()?,
            only_pages: asked.pages,
            past: past.clone(),
        })?;
        let old = past.into_iter().filter(|blob| !blobs.contains(blob));
        for blob in old.chain(blobs.iter().cloned()) {
            answer = answer.kept_file(&blob, &blob, Presentation::Inline);
        }
        answer = links::with(answer, &linked);
        Ok(answer.watch(Subject::new("project", id), &[]))
    }

    #[put("/projects/{id}")]
    fn change(id: Id, input: Json<ProjectInput>) -> Result<Answer> {
        projects::change(current(id, Role::Edit)?.project, input.0)?;
        Ok(done())
    }

    #[post("/projects/{id}/copy")]
    fn copy(id: Id, input: Json<ProjectInput>) -> Result<Answer> {
        let held = any(id, Role::View)?;
        let title = input.0.title.unwrap_or_else(|| held.project.title.clone());
        Ok(to(&projects::copy(&held, &title)?))
    }

    #[put("/projects/{id}/starred")]
    fn star(id: Id, input: Json<On>) -> Result<Answer> {
        any(id, Role::View)?;
        shelf::star(id, input.on)?;
        Ok(done())
    }

    #[put("/projects/{id}/archived")]
    fn archive(id: Id, input: Json<On>) -> Result<Answer> {
        any(id, Role::View)?;
        shelf::archive(id, input.on)?;
        Ok(done())
    }

    #[put("/projects/{id}/tags")]
    fn tag(id: Id, input: Json<TagsInput>) -> Result<Answer> {
        any(id, Role::View)?;
        shelf::tag(id, &input.tags)?;
        Ok(done())
    }

    #[put("/rich")]
    fn write_rich(input: Json<On>) -> Result<Answer> {
        shelf::write_rich(input.on)?;
        Ok(done())
    }

    #[put("/projects/{id}/template")]
    fn offer(id: Id, input: Json<On>) -> Result<Answer> {
        projects::offer(&any(id, Role::Owner)?.project, input.on)?;
        Ok(done())
    }

    #[put("/projects/{id}/trashed")]
    fn trash(id: Id, input: Json<On>) -> Result<Answer> {
        projects::trash(&any(id, Role::Owner)?.project, input.on)?;
        Ok(done())
    }

    #[delete("/projects/{id}")]
    fn delete(id: Id) -> Result<Answer> {
        projects::delete(&any(id, Role::Owner)?.project)?;
        Ok(redirect("/"))
    }

    #[post("/projects/{id}/save")]
    fn save(id: Id, input: Json<SaveInput>) -> Result<Answer> {
        data(&room::save(&current(id, Role::Edit)?, input.wrote)?)
    }

    #[post("/projects/{id}/keep")]
    fn keep(id: Id, input: Json<KeepInput>) -> Result<Answer> {
        room::settled(&current(id, Role::Edit)?, input.anyway)?;
        history::keep(&current(id, Role::Edit)?.project, history::BEFORE)?;
        Ok(done())
    }

    #[post("/projects/{id}/entries/{entry}/bring")]
    fn bring_text(id: Id, entry: Id) -> Result<Answer> {
        room::bring(&current(id, Role::Edit)?, entry)?;
        Ok(done())
    }

    fn take(id: Id, folder: &str, blobs: Vec<Blob>) -> Result<Answer> {
        room::save(&current(id, Role::Edit)?, false)?;
        let project = changing(id)?;
        let count = blobs.len();
        let mut fresh = Vec::new();
        for blob in blobs {
            fresh.extend(taking::take(&project, folder, blob)?);
        }
        if fresh.len() < count {
            wrote(id)?;
        }
        data(&fresh)
    }

    #[post("/projects/{id}/entries")]
    fn add_entry(id: Id, input: Json<PathInput>) -> Result<Answer> {
        let project = changing(id)?;
        let PathInput { path, folder, text } = input.0;
        let holds = if folder {
            Holds::Folder
        } else {
            Holds::Text(text)
        };
        entries::add(&project, &path, holds)?;
        wrote(id)?;
        Ok(done())
    }

    #[post("/projects/{id}/files")]
    fn add_files(id: Id, input: Json<FolderInput>) -> Result<Answer> {
        current(id, Role::Edit)?;
        take(id, &input.folder, files())
    }

    #[post("/projects/{id}/pictures")]
    fn add_picture(id: Id, input: Json<FolderInput>) -> Result<Answer> {
        let project = changing(id)?;
        let blob = files().into_iter().next();
        let blob = blob.ok_or_else(|| refuse("Choose a picture", "Wähle ein Bild"))?;
        let path = taking::beside(&project, &input.folder, blob)?;
        wrote(id)?;
        data(&path)
    }

    #[post("/projects/{id}/from-files")]
    fn take_file(id: Id, input: Json<FromFiles>) -> Result<Answer> {
        current(id, Role::Edit)?;
        if links::link(&changing(id)?, &input.folder, &input.file)? {
            wrote(id)?;
            return Ok(done());
        }
        let blob = drive::copied(&input.file)?;
        take(id, &input.folder, vec![blob])
    }

    #[post("/projects/{id}/entries/{entry}/own")]
    fn own_file(id: Id, entry: Id) -> Result<Answer> {
        links::own(&changing(id)?, entry)?;
        wrote(id)?;
        Ok(done())
    }

    #[post("/projects/{id}/pdf")]
    fn keep_pdf(id: Id, input: Json<PdfInput>) -> Result<Answer> {
        let held = any(id, Role::View)?;
        let pdf = files().into_iter().next().ok_or_else(Error::not_found)?;
        if drive::keep(&held, input.folder.as_deref(), &pdf)? {
            return Ok(done());
        }
        Ok(invalid("folder", "where"))
    }

    #[get("/projects/{id}/people", read_only)]
    fn readers(id: Id) -> Result<Answer> {
        data(&notify::readers(&any(id, Role::Comment)?)?)
    }

    #[get("/projects/{id}/doi")]
    fn source(id: Id, asked: Query<Words>) -> Result<Answer> {
        any(id, Role::Comment)?;
        data(&doi::entry(&asked.q)?)
    }

    #[get("/projects/{id}/entries/{entry}", read_only)]
    fn entry_text(id: Id, entry: Id, asked: Query<PartQuery>) -> Result<Answer> {
        any(id, Role::View)?;
        let entry = entries::get(id, entry)?;
        if entry.kind != "text" {
            return Err(Error::not_found());
        }
        data(&long::part(Place::Entry, entry.id, asked.part)?)
    }

    #[put("/projects/{id}/entries/{entry}")]
    fn rename_entry(id: Id, entry: Id, input: Json<PathInput>) -> Result<Answer> {
        let project = changing(id)?;
        entries::rename(&project, entry, &input.path)?;
        wrote(id)?;
        Ok(done())
    }

    #[delete("/projects/{id}/entries/{entry}")]
    fn remove_entry(id: Id, entry: Id) -> Result<Answer> {
        room::save(&current(id, Role::Edit)?, false)?;
        entries::remove(&current(id, Role::Edit)?.project, entry)?;
        wrote(id)?;
        Ok(done())
    }

    #[get("/people", read_only)]
    fn find_people(asked: Query<Words>) -> Result<Answer> {
        data(&people::find(&asked.q)?)
    }

    #[put("/projects/{id}/sharing")]
    fn share(id: Id, input: Json<ShareInput>) -> Result<Answer> {
        people::let_in(&any(id, Role::Owner)?, &input.id, input.role)?;
        Ok(done())
    }

    #[put("/projects/{id}/owner")]
    fn give(id: Id, input: Json<OwnerInput>) -> Result<Answer> {
        people::give(&current(id, Role::Owner)?, &input.id)?;
        Ok(done())
    }

    #[get("/projects/{id}/versions", read_only)]
    fn versions(id: Id, asked: Query<Before>) -> Result<Answer> {
        any(id, Role::View)?;
        data(&Past {
            versions: history::list(id, asked.before, asked.named)?,
        })
    }

    #[get("/projects/{id}/versions/{version}", read_only)]
    fn version(id: Id, version: Id) -> Result<Answer> {
        any(id, Role::View)?;
        let mut kept = history::get(id, version)?.kept.0;
        kept.iter_mut().for_each(|one| one.linked = None);
        data(&kept)
    }

    #[get("/projects/{id}/versions/{version}/changes", read_only)]
    fn version_changes(id: Id, version: Id, asked: Query<Own>) -> Result<Answer> {
        any(id, Role::View)?;
        data(&changes::of(id, version, asked.own)?)
    }

    #[get("/projects/{id}/versions/{version}/text", read_only)]
    fn version_text(id: Id, version: Id, asked: Query<TextQuery>) -> Result<Answer> {
        any(id, Role::View)?;
        data(&history::text(id, version, &asked.path, asked.part)?)
    }

    #[get("/projects/{id}/contents/{content}/{part}", read_only)]
    fn content(id: Id, content: Id, part: i32) -> Result<Answer> {
        any(id, Role::View)?;
        data(&history::part(id, content, part)?)
    }

    #[post("/projects/{id}/versions")]
    fn name_version(id: Id, input: Json<LabelInput>) -> Result<Answer> {
        let project = current(id, Role::Edit)?.project;
        history::label(&project, input.version, &input.label)?;
        Ok(done())
    }

    #[post("/projects/{id}/restore")]
    fn restore(id: Id, input: Json<RestoreInput>) -> Result<Answer> {
        room::settled(&current(id, Role::Edit)?, input.anyway)?;
        let project = current(id, Role::Edit)?.project;
        history::restore(&project, input.version, input.path.as_deref())?;
        Ok(done())
    }

    #[post("/projects/{id}/late")]
    fn late(id: Id, input: Json<Late>) -> Result<Answer> {
        data(&history::left(&current(id, Role::Edit)?, &input)?)
    }

    #[post("/projects/{id}/remarks")]
    fn remark(id: Id, input: Json<RemarkInput>) -> Result<Answer> {
        remarks::add(&current(id, Role::Comment)?, input.0)?;
        Ok(done())
    }

    #[put("/projects/{id}/remarks/{remark}")]
    fn change_remark(id: Id, remark: Id, input: Json<StateInput>) -> Result<Answer> {
        remarks::change(&current(id, Role::Comment)?, remark, &input)?;
        Ok(done())
    }

    #[delete("/projects/{id}/remarks/{remark}")]
    fn delete_remark(id: Id, remark: Id) -> Result<Answer> {
        remarks::delete(&current(id, Role::Comment)?, remark)?;
        Ok(done())
    }
}
