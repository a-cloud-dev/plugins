mod kind;
mod model;
mod names;
mod start;
mod templates;
mod work;

pub use kind::Kind;
pub use model::{Opened, Options, Place};
pub use start::{Found, Recent, Start};
pub use work::{Editor, Saved};

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::{model, start, work};

    #[data]
    struct Chosen {
        file: String,
    }

    #[data]
    struct Sought {
        #[serde(default)]
        kind: String,
        #[serde(default)]
        words: String,
        limit: u32,
    }

    #[data]
    struct Wanted {
        kind: String,
        template: Option<String>,
        name: Option<String>,
        folder: Option<String>,
        language: Option<String>,
    }

    #[data]
    struct Target {
        folder: String,
    }

    #[data]
    struct Version {
        version: String,
    }

    #[data]
    struct Copy {
        folder: Option<String>,
        extension: Option<String>,
        name: Option<String>,
    }

    #[data]
    struct Export {
        extension: String,
        folder: Option<String>,
        name: Option<String>,
    }

    #[data]
    struct Options {
        kind: String,
        content: String,
    }

    #[data]
    struct Learned {
        word: String,
        known: bool,
    }

    #[data]
    struct Pin {
        pinned: bool,
    }

    #[data]
    struct Standing {
        #[serde(default)]
        at: String,
    }

    #[get("/", read_only)]
    fn home() -> Result<Answer> {
        start::screen(None)
    }

    #[get("/documents", read_only)]
    fn documents() -> Result<Answer> {
        start::screen(Some(crate::Kind::Document))
    }

    #[get("/sheets", read_only)]
    fn sheets() -> Result<Answer> {
        start::screen(Some(crate::Kind::Sheet))
    }

    #[get("/slides", read_only)]
    fn slides() -> Result<Answer> {
        start::screen(Some(crate::Kind::Slides))
    }

    #[post("/open")]
    fn open(chosen: Json<Chosen>) -> Result<Answer> {
        let entry = work::openable(&chosen.file)?;
        model::remember(&entry)?;
        Ok(redirect(format!("/edit/{}", entry.id)))
    }

    #[post("/new")]
    fn create(wanted: Json<Wanted>) -> Result<Answer> {
        let Wanted {
            kind,
            template,
            name,
            folder,
            language,
        } = wanted.0;
        let kind = kind.parse()?;
        let entry = work::create(
            kind,
            template.as_deref(),
            name,
            folder,
            language.as_deref() == Some("de"),
        )?;
        Ok(redirect(format!("/edit/{}", entry.id)))
    }

    #[post("/place")]
    fn place(chosen: Json<Target>) -> Result<Answer> {
        work::choose_place(&chosen.folder)?;
        Ok(redirect("/"))
    }

    #[get("/edit/{file}", read_only)]
    fn edit(file: String, standing: Query<Standing>) -> Result<Answer> {
        work::screen(&file, &standing.at)
    }

    #[get("/edit/{file}/now", read_only)]
    fn now(file: String) -> Result<Answer> {
        data(&work::now(&file)?)
    }

    #[post("/edit/{file}/seen")]
    fn seen(file: String) -> Result<Answer> {
        model::remember(&work::openable(&file)?)?;
        Ok(done())
    }

    #[post("/edit/{file}/save")]
    fn save(file: String, version: Json<Version>) -> Result<Answer> {
        data(&work::save(&file, &version.version)?)
    }

    #[post("/edit/{file}/copy")]
    fn copy(file: String, copy: Json<Copy>) -> Result<Answer> {
        let Copy {
            folder,
            extension,
            name,
        } = copy.0;
        data(&work::copy(&file, folder, extension, name)?.id)
    }

    #[post("/edit/{file}/export")]
    fn export(file: String, export: Json<Export>) -> Result<Answer> {
        let Export {
            extension,
            folder,
            name,
        } = export.0;
        data(&work::export(&file, &extension, folder, name)?.name)
    }

    #[post("/options")]
    fn options(options: Json<Options>) -> Result<Answer> {
        let Options { kind, content } = options.0;
        work::keep_options(kind.parse()?, &content)?;
        Ok(done())
    }

    #[post("/words")]
    fn learn(learned: Json<Learned>) -> Result<Answer> {
        work::learn(&learned.word, learned.known)?;
        Ok(done())
    }

    #[get("/recent", read_only)]
    fn recent(sought: Query<Sought>) -> Result<Answer> {
        let Sought { kind, words, limit } = sought.0;
        let kind = (!kind.is_empty()).then(|| kind.parse()).transpose()?;
        data(&start::found(kind, &words, limit)?)
    }

    #[post("/recent/{file}/pin")]
    fn pin(file: String, pin: Json<Pin>) -> Result<Answer> {
        model::pin(&file, pin.pinned)?;
        Ok(done())
    }

    #[delete("/recent/{file}")]
    fn forget(file: String) -> Result<Answer> {
        model::forget(&file)?;
        Ok(done())
    }
}

#[acloud::jobs]
mod nightly {
    use acloud::prelude::*;

    use crate::model;

    #[job(daily = "03:20")]
    fn tidy() -> Result<()> {
        LOOK_OVER.enqueue(&String::new())
    }

    #[job]
    fn look_over(last: String) -> Result<()> {
        match model::look_over(&last)? {
            Some(last) => LOOK_OVER.enqueue(&last),
            None => Ok(()),
        }
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::model;

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        model::lose(node.id())
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn withdrawn(node: Node) -> Result<()> {
        model::lose(node.id())
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        model::person_gone(&person)
    }
}
