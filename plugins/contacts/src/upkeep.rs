#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, Presentation, data, done, files, invalid, redirect, show};
    use acloud::prelude::*;

    use crate::books::Books;
    use crate::deeds;
    use crate::exchange::export::{self, Wanted};
    use crate::exchange::import;
    use crate::history;
    use crate::inputs::*;
    use crate::language::refuse;
    use crate::merge::{self, Choice};
    use crate::sharing::{self, BookInput, GrantInput};
    use crate::views::{self, Frame};

    #[get("/merge")]
    fn suggestions(query: Query<PageQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let person = me()?.id;
        let page = usize::try_from(query.page).unwrap_or_default();
        show(&views::Merge {
            frame: Frame::load(&books, &person)?,
            suggestions: merge::suggestions(&books, &person, page)?,
        })
    }

    #[get("/merge/chosen")]
    fn compare(query: Query<IdsQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let ids = query.ids.split(',').filter_map(|id| id.parse::<i64>().ok());
        let ids: Vec<Id> = ids.map(Id::from).collect();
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
    fn merge_every() -> Result<Answer> {
        merge::merge_all(&Books::load()?, &me()?.id)?;
        Ok(done())
    }

    #[post("/merge/dismiss")]
    fn dismiss(input: Json<IdsInput>) -> Result<Answer> {
        merge::dismiss(&Books::seen()?, &me()?.id, &input.ids)?;
        Ok(done())
    }

    #[delete("/merge/dismiss")]
    fn dismiss_again() -> Result<Answer> {
        merge::dismiss_again(&me()?.id)?;
        Ok(done())
    }

    #[get("/exchange")]
    fn exchange(query: Query<ExchangeQuery>) -> Result<Answer> {
        let books = Books::load()?;
        show(&views::Exchange {
            frame: Frame::load(&books, &me()?.id)?,
            label: query.label.clone(),
            book: query.book.clone(),
        })
    }

    #[post("/import")]
    fn begin_import(input: Json<ImportInput>) -> Result<Answer> {
        let sent = files();
        let Some(file) = sent.first() else {
            let reason = refuse("Choose a file", "Wähle eine Datei");
            return Ok(invalid("files", reason.message()));
        };
        match import::begin(&Books::load()?, file, &input.book, &input.label) {
            Ok(id) => Ok(redirect(format!("/import/{id}"))),
            Err(error) if error.kind() == acloud::ErrorKind::Invalid => {
                Ok(invalid("files", error.message()))
            }
            Err(error) => Err(error),
        }
    }

    #[get("/import/{id}")]
    fn importing(id: Id) -> Result<Answer> {
        let books = Books::load()?;
        show(&views::Importing {
            report: import::report(&books, id)?,
            frame: Frame::load(&books, &me()?.id)?,
        })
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

    #[get("/history")]
    fn changes(query: Query<PageQuery>) -> Result<Answer> {
        let books = Books::load()?;
        show(&views::History {
            frame: Frame::load(&books, &me()?.id)?,
            deeds: deeds::all(&books, query.page)?,
        })
    }

    #[get("/history/{id}")]
    fn before(id: Id) -> Result<Answer> {
        data(&views::Before {
            fields: history::before(&Books::seen()?, id)?,
        })
    }

    #[get("/bin")]
    fn bin(query: Query<PageQuery>) -> Result<Answer> {
        let books = Books::load()?;
        show(&views::Bin {
            frame: Frame::load(&books, &me()?.id)?,
            events: history::bin(&books, query.page)?,
        })
    }

    #[delete("/bin")]
    fn empty_bin(input: Json<BinInput>) -> Result<Answer> {
        history::forget(&Books::load()?, input.ids.as_deref())?;
        Ok(done())
    }

    #[post("/undo")]
    fn undo(input: Json<StepInput>) -> Result<Answer> {
        data(&history::undo(&Books::load()?, &input.step)?)
    }

    #[post("/restore")]
    fn restore(input: Json<IdsInput>) -> Result<Answer> {
        data(&history::restore(&Books::load()?, &input.ids)?)
    }

    #[post("/restore/time")]
    fn restore_to(input: Json<TimeInput>) -> Result<Answer> {
        data(&history::restore_to(&Books::load()?, input.at)?)
    }

    #[get("/books")]
    fn books() -> Result<Answer> {
        let books = Books::load()?;
        show(&views::AddressBooks {
            frame: Frame::of(&books, &me()?.id, true)?,
        })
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
