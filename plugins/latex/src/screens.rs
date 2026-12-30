#[acloud::pages]
mod handlers {
    use acloud::pages::{Answer, data, done, files, invalid, redirect, show};
    use acloud::prelude::*;

    use crate::access::{Role, any, current};
    use crate::asked::{
        At, Before, FolderInput, FromFiles, KeepInput, LabelInput, NewInput, On, Own, OwnerInput,
        PartQuery, PathInput, PdfInput, RestoreInput, SaveInput, ShareInput, TagsInput, TextQuery,
        Words,
    };
    use crate::code::{self, KeyInput, PullInput, PushInput, Wanted};
    use crate::entries::{self, Holds};
    use crate::history::Late;
    use crate::language::refuse;
    use crate::long::{self, Place};
    use crate::people::{self, wrote};
    use crate::projects::{self, ProjectInput};
    use crate::remarks::{self, RemarkInput, StateInput};
    use crate::tables::Project;
    use crate::views::{Open, Past, Projects, brought, to, written};
    use crate::zotero::{Chosen, ZoteroKey};
    use crate::{
        changes, desk, doi, drive, history, links, notify, room, shelf, sources, taking, unpacking,
        zotero,
    };

    fn did<T>(made: Result<T>) -> Result<Answer> {
        made.map(|_| done())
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
            has_code: doi::has_code()?,
        })
    }

    #[post("/projects")]
    fn create(input: Json<NewInput>) -> Result<Answer> {
        Ok(to(&projects::from_template(&input.title, &input.template)?))
    }

    #[post("/projects/zip")]
    fn bring() -> Result<Answer> {
        let blob = files().into_iter().next();
        let blob = blob.ok_or_else(|| refuse("Choose a file", "Wähle eine Datei"))?;
        Ok(brought(&projects::from_file(blob)?))
    }

    #[get("/projects/{id}/zip/{entry}")]
    fn zip_waiting(id: Id, entry: Id) -> Result<Answer> {
        current(id, Role::Edit)?;
        data(&unpacking::list(id, entry)?)
    }

    #[post("/projects/{id}/zip/{entry}")]
    fn zip_done(id: Id, entry: Id, input: Json<On>) -> Result<Answer> {
        unpacking::finish(&changing(id)?, entry, input.on)?;
        written(id)
    }

    #[post("/projects/code")]
    fn begin_from_code(input: Json<Wanted>) -> Result<Answer> {
        Ok(brought(&code::begin(&input)?))
    }

    #[get("/projects/{id}/code")]
    fn code_shown(id: Id) -> Result<Answer> {
        data(&code::shown(&current(id, Role::Edit)?)?)
    }

    #[put("/projects/{id}/code")]
    fn code_connect(id: Id, input: Json<Wanted>) -> Result<Answer> {
        did(code::connect(&current(id, Role::Owner)?, &input))
    }

    #[delete("/projects/{id}/code")]
    fn code_unlink(id: Id) -> Result<Answer> {
        did(code::unlink(current(id, Role::Owner)?.project.id))
    }

    #[put("/projects/{id}/code/key")]
    fn code_key(id: Id, input: Json<KeyInput>) -> Result<Answer> {
        did(code::write_key(&current(id, Role::Edit)?, &input.key))
    }

    #[post("/projects/{id}/code/fetch")]
    fn code_fetch(id: Id, input: Json<PullInput>) -> Result<Answer> {
        data(&code::pull(&current(id, Role::Edit)?, &input)?)
    }

    #[get("/projects/{id}/code/change")]
    fn code_change(id: Id, asked: Query<Words>) -> Result<Answer> {
        data(&code::inside(&current(id, Role::Edit)?, &asked.q)?)
    }

    #[post("/projects/{id}/code/send")]
    fn code_send(id: Id, input: Json<PushInput>) -> Result<Answer> {
        data(&code::push(&current(id, Role::Edit)?, input.0)?)
    }

    #[get("/projects/{id}/zotero")]
    fn zotero_shown(id: Id) -> Result<Answer> {
        data(&zotero::shown(&current(id, Role::Edit)?)?)
    }

    #[put("/projects/{id}/zotero")]
    fn zotero_key(id: Id, input: Json<ZoteroKey>) -> Result<Answer> {
        did(zotero::write_key(&current(id, Role::Edit)?, &input.key))
    }

    #[post("/projects/{id}/zotero")]
    fn zotero_fetch(id: Id, input: Json<Chosen>) -> Result<Answer> {
        let blob = zotero::fetched(&current(id, Role::Edit)?, &input)?;
        taking::all(id, "", vec![blob])
    }

    #[post("/projects/from-files")]
    fn begin_from_files(input: Json<FromFiles>) -> Result<Answer> {
        Ok(brought(&drive::begin(&input.file)?))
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
        desk::shown(any(id, Role::View)?, asked.0)
    }

    #[put("/projects/{id}")]
    fn change(id: Id, input: Json<ProjectInput>) -> Result<Answer> {
        did(projects::change(current(id, Role::Edit)?.project, input.0))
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
        did(shelf::star(id, input.on))
    }

    #[put("/projects/{id}/archived")]
    fn archive(id: Id, input: Json<On>) -> Result<Answer> {
        any(id, Role::View)?;
        did(shelf::archive(id, input.on))
    }

    #[put("/projects/{id}/tags")]
    fn tag(id: Id, input: Json<TagsInput>) -> Result<Answer> {
        any(id, Role::View)?;
        did(shelf::tag(id, &input.tags))
    }

    #[put("/rich")]
    fn write_rich(input: Json<On>) -> Result<Answer> {
        did(shelf::write_rich(input.on))
    }

    #[put("/projects/{id}/template")]
    fn offer(id: Id, input: Json<On>) -> Result<Answer> {
        did(projects::offer(&any(id, Role::Owner)?.project, input.on))
    }

    #[put("/projects/{id}/trashed")]
    fn trash(id: Id, input: Json<On>) -> Result<Answer> {
        did(projects::trash(&any(id, Role::Owner)?.project, input.on))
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
        did(history::keep(
            &current(id, Role::Edit)?.project,
            history::BEFORE,
        ))
    }

    #[post("/projects/{id}/entries/{entry}/bring")]
    fn bring_text(id: Id, entry: Id) -> Result<Answer> {
        did(room::bring(&current(id, Role::Edit)?, entry))
    }

    #[post("/projects/{id}/entries")]
    fn add_entry(id: Id, input: Json<PathInput>) -> Result<Answer> {
        let project = changing(id)?;
        let PathInput { path, folder, text } = input.0;
        let holds = match folder {
            true => Holds::Folder,
            false => Holds::Text(text),
        };
        entries::add(&project, &path, holds)?;
        written(id)
    }

    #[post("/projects/{id}/files")]
    fn add_files(id: Id, input: Json<FolderInput>) -> Result<Answer> {
        taking::all(id, &input.folder, files())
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
        if links::link(&changing(id)?, &input.folder, &input.file)? {
            wrote(id)?;
            return Ok(done());
        }
        let blob = drive::copied(&input.file)?;
        taking::all(id, &input.folder, vec![blob])
    }

    #[post("/projects/{id}/entries/{entry}/own")]
    fn own_file(id: Id, entry: Id) -> Result<Answer> {
        links::own(&changing(id)?, entry)?;
        written(id)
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

    #[get("/projects/{id}/sources", read_only)]
    fn other_sources(id: Id, asked: Query<Words>) -> Result<Answer> {
        any(id, Role::Comment)?;
        data(&sources::elsewhere(id, &asked.q)?)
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
        written(id)
    }

    #[delete("/projects/{id}/entries/{entry}")]
    fn remove_entry(id: Id, entry: Id) -> Result<Answer> {
        room::save(&current(id, Role::Edit)?, false)?;
        entries::remove(&current(id, Role::Edit)?.project, entry)?;
        written(id)
    }

    #[get("/people", read_only)]
    fn find_people(asked: Query<Words>) -> Result<Answer> {
        data(&people::find(&asked.q)?)
    }

    #[put("/projects/{id}/sharing")]
    fn share(id: Id, input: Json<ShareInput>) -> Result<Answer> {
        did(people::let_in(
            &any(id, Role::Owner)?,
            &input.id,
            input.role,
        ))
    }

    #[put("/projects/{id}/owner")]
    fn give(id: Id, input: Json<OwnerInput>) -> Result<Answer> {
        did(people::give(&current(id, Role::Owner)?, &input.id))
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
        did(history::label(&project, input.version, &input.label))
    }

    #[post("/projects/{id}/restore")]
    fn restore(id: Id, input: Json<RestoreInput>) -> Result<Answer> {
        room::settled(&current(id, Role::Edit)?, input.anyway)?;
        let project = current(id, Role::Edit)?.project;
        let path = input.path.as_deref();
        did(history::restore(&project, input.version, path))
    }

    #[post("/projects/{id}/late")]
    fn late(id: Id, input: Json<Late>) -> Result<Answer> {
        data(&history::left(&current(id, Role::Edit)?, &input)?)
    }

    #[post("/projects/{id}/remarks")]
    fn remark(id: Id, input: Json<RemarkInput>) -> Result<Answer> {
        did(remarks::add(&current(id, Role::Comment)?, input.0))
    }

    #[put("/projects/{id}/remarks/{remark}")]
    fn change_remark(id: Id, remark: Id, input: Json<StateInput>) -> Result<Answer> {
        did(remarks::change(
            &current(id, Role::Comment)?,
            remark,
            &input,
        ))
    }

    #[delete("/projects/{id}/remarks/{remark}")]
    fn delete_remark(id: Id, remark: Id) -> Result<Answer> {
        did(remarks::delete(&current(id, Role::Comment)?, remark))
    }
}
