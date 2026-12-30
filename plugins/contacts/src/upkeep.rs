#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, Presentation, data, done, files, invalid, redirect, show};
    use acloud::prelude::*;
    use acloud::serde_json::json;

    use crate::apart;
    use crate::books::Books;
    use crate::deeds;
    use crate::events;
    use crate::exchange::drive;
    use crate::exchange::export::{self, Wanted};
    use crate::exchange::import::{self, Way};
    use crate::history;
    use crate::inputs::*;
    use crate::journal::Step;
    use crate::language::refuse;
    use crate::merge::{self, Choice};
    use crate::paper;
    use crate::photos;
    use crate::prefs;
    use crate::rest::{reached, restored};
    use crate::sharing::{self, BookInput, GrantInput};
    use crate::views::{self, Frame};

    #[get("/merge")]
    fn suggestions(query: Query<MergeQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let person = me()?.id;
        let page = usize::try_from(query.page).unwrap_or_default();
        let suggestions = merge::suggestions(&books, &person, page, &query.of)?;
        let faces = photos::faces(&merge::pictured(&suggestions.groups))?;
        let page = views::Merge {
            frame: Frame::load(&books, &person)?,
            of: query.of.clone(),
            suggestions,
        };
        Ok(photos::with_faces(show(&page)?, &faces))
    }

    #[get("/merge/chosen")]
    fn compare(query: Query<IdsQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let ids = numbers(&query.ids);
        show(&views::MergeChosen {
            frame: Frame::load(&books, &me()?.id)?,
            group: merge::chosen(&books, &ids)?,
        })
    }

    #[post("/merge")]
    fn merge_some(input: Json<Choice>) -> Result<Answer> {
        merge::merge(&Books::load()?, &input)?;
        Ok(done())
    }

    #[post("/merge/chosen")]
    fn merge_chosen(input: Json<Choice>) -> Result<Answer> {
        let id = merge::merge(&Books::load()?, &input)?;
        Ok(redirect(format!("/c/{id}")))
    }

    #[post("/merge/all")]
    fn merge_every(input: Json<AgainInput>) -> Result<Answer> {
        let step = Step::again("merged", &input.step)?;
        let is_done = merge::merge_all(&Books::load()?, &step, &input.of)?;
        reached((!is_done).then(|| AgainInput {
            step: step.id,
            of: input.of.clone(),
        }))
    }

    #[post("/merge/dismiss")]
    fn dismiss(input: Json<IdsInput>) -> Result<Answer> {
        apart::dismiss(&Books::load()?, &me()?.id, &input.ids)?;
        Ok(done())
    }

    #[delete("/merge/dismiss")]
    fn dismiss_again() -> Result<Answer> {
        apart::dismiss_again(&me()?.id)?;
        Ok(done())
    }

    #[get("/exchange")]
    fn exchange(query: Query<ExchangeQuery>) -> Result<Answer> {
        exchanged(&query, String::new())
    }

    fn exchanged(query: &ExchangeQuery, problem: String) -> Result<Answer> {
        let books = Books::load()?;
        show(&views::Exchange {
            frame: Frame::load(&books, &me()?.id)?,
            problem,
            label: query.label.clone(),
            book: query.book.clone(),
        })
    }

    fn looked_at(id: Result<Id>, refused: impl FnOnce(&str) -> Result<Answer>) -> Result<Answer> {
        match id {
            Ok(id) => Ok(redirect(format!("/import/{id}"))),
            Err(error) if error.kind() == acloud::ErrorKind::Invalid => refused(error.message()),
            Err(error) => Err(error),
        }
    }

    #[post("/import")]
    fn look(input: Json<ImportInput>) -> Result<Answer> {
        let books = Books::load()?;
        let id = match files().first() {
            Some(file) => import::look(&books, file),
            None if input.file.is_empty() => Err(refuse("Choose a file", "Wähle eine Datei")),
            None => drive::take(&input.file).and_then(|file| import::look(&books, &file)),
        };
        looked_at(id, |reason| Ok(invalid("files", reason)))
    }

    #[get("/open/{file}")]
    fn open_file(file: String) -> Result<Answer> {
        let books = Books::load()?;
        let id = drive::take(&file).and_then(|file| import::look(&books, &file));
        looked_at(id, |reason| {
            exchanged(&ExchangeQuery::default(), reason.to_owned())
        })
    }

    #[get("/import/{id}")]
    fn importing(id: Id, query: Query<PageQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let page = usize::try_from(query.page).unwrap_or_default();
        show(&views::Importing {
            report: import::report(&books, id, page)?,
            frame: Frame::load(&books, &me()?.id)?,
        })
    }

    #[post("/import/{id}")]
    fn begin_import(id: Id, input: Json<Way>) -> Result<Answer> {
        import::begin(&Books::load()?, id, &input)?;
        Ok(done())
    }

    #[delete("/import/{id}")]
    fn forget_import(id: Id) -> Result<Answer> {
        import::forget(id)?;
        Ok(redirect("/exchange"))
    }

    #[post("/import/{id}/next")]
    fn proceed(id: Id) -> Result<Answer> {
        import::proceed(&Books::load()?, id)?;
        Ok(done())
    }

    #[post("/export")]
    fn begin_export(input: Json<Wanted>) -> Result<Answer> {
        let id = export::begin(&Books::load()?, &input)?;
        Ok(redirect(format!("/export/{id}")))
    }

    #[get("/export/{id}")]
    fn exporting(id: Id) -> Result<Answer> {
        let books = Books::load()?;
        let (state, file) = export::state(id)?;
        let answer = show(&views::Exported {
            frame: Frame::load(&books, &me()?.id)?,
            state,
        })?;
        Ok(match file {
            Some(file) => answer.file("export", &file, Presentation::Download),
            None => answer,
        })
    }

    #[post("/export/{id}/next")]
    fn proceed_export(id: Id) -> Result<Answer> {
        export::proceed(&Books::load()?, id)?;
        Ok(done())
    }

    #[post("/export/{id}/save")]
    fn save_export(id: Id, input: Json<FolderInput>) -> Result<Answer> {
        match drive::save(id, &input.folder) {
            Ok(saved) => data(&saved),
            Err(error) if error.kind() == acloud::ErrorKind::Invalid => {
                Ok(invalid("folder", error.message()))
            }
            Err(error) => Err(error),
        }
    }

    #[get("/print")]
    fn printing(query: Query<PrintQuery>) -> Result<Answer> {
        let books = Books::load()?;
        show(&views::Print {
            frame: Frame::load(&books, &me()?.id)?,
            ids: query.ids(),
            query: query.list(),
        })
    }

    #[get("/print/cards")]
    fn on_paper(query: Query<PrintQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let ids = query.ids();
        data(&if ids.is_empty() {
            paper::portion(&books, &prefs::load(&me()?.id)?, &query.list())?
        } else {
            paper::chosen(&books, &ids)?
        })
    }

    #[get("/history")]
    fn changes(query: Query<PageQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let answer = show(&views::History {
            frame: Frame::load(&books, &me()?.id)?,
            deeds: deeds::all(&books, query.page)?,
        })?;
        Ok(books.watched("", answer, &["frame", "deeds"]))
    }

    #[get("/history/{id}")]
    fn before(id: Id) -> Result<Answer> {
        data(&views::Before {
            fields: history::before(&Books::load()?, id)?,
        })
    }

    #[get("/bin")]
    fn bin(query: Query<PageQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let answer = show(&views::Bin {
            frame: Frame::load(&books, &me()?.id)?,
            events: events::bin(&books, query.page)?,
        })?;
        Ok(books.watched("", answer, &["frame", "events"]))
    }

    #[delete("/bin")]
    fn empty_bin(input: Json<BinInput>) -> Result<Answer> {
        history::forget(&Books::load()?, input.ids.as_deref())?;
        Ok(done())
    }

    #[post("/undo")]
    fn undo(input: Json<StepInput>) -> Result<Answer> {
        let step = Step::again("undone", &input.again)?;
        let found = history::undo(&Books::load()?, &step, &input.step, &input.place)?;
        restored(
            &found,
            |left| json!({"step": input.step, "again": step.id, "ids": left, "after": found.after}),
        )
    }

    #[post("/restore")]
    fn restore(input: Json<IdsInput>) -> Result<Answer> {
        let step = Step::again("restored", &input.step)?;
        let found = history::restore(&Books::load()?, &step, &input.ids)?;
        restored(&found, |left| json!({"ids": left, "step": step.id}))
    }

    #[post("/restore/time")]
    fn restore_to(input: Json<TimeInput>) -> Result<Answer> {
        let step = Step::again("rolled_back", &input.step)?;
        let found = history::restore_to(&Books::load()?, &step, input.at, &input.place)?;
        restored(
            &found,
            |left| json!({"at": input.at, "step": step.id, "ids": left, "after": found.after}),
        )
    }

    #[get("/books")]
    fn books() -> Result<Answer> {
        let books = Books::load()?;
        let answer = show(&views::AddressBooks {
            frame: Frame::of(&books, &me()?.id, true)?,
        })?;
        Ok(books.watched("", answer, &["frame"]))
    }

    #[post("/books")]
    fn create_book(input: Json<BookInput>) -> Result<Answer> {
        sharing::create(&input)?;
        Ok(done())
    }

    #[put("/books/{id}")]
    fn change_book(id: String, input: Json<BookInput>) -> Result<Answer> {
        sharing::update(&Books::load()?, &id, &input)?;
        Ok(done())
    }

    #[delete("/books/{id}")]
    fn delete_book(id: String, input: Json<NameInput>) -> Result<Answer> {
        sharing::delete(&Books::load()?, &id, &input.name)?;
        Ok(done())
    }

    #[post("/books/{id}/shares")]
    fn grant(id: String, input: Json<GrantInput>) -> Result<Answer> {
        sharing::grant(&Books::load()?, &id, &input)?;
        Ok(done())
    }

    #[delete("/books/{id}/shares/{share}")]
    fn revoke(id: String, share: String) -> Result<Answer> {
        sharing::revoke(&Books::load()?, &id, &share)?;
        Ok(done())
    }

    #[post("/books/{id}/leave")]
    fn leave(id: String) -> Result<Answer> {
        sharing::leave(&Books::load()?, &id)?;
        Ok(done())
    }

    #[get("/parties")]
    fn parties(query: Query<TextQuery>) -> Result<Answer> {
        data(&sharing::parties(&query.q)?)
    }
}
