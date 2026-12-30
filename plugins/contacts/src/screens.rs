#[acloud::pages(with = [crate::upkeep::handlers])]
mod handlers {
    use acloud::ErrorKind;
    use acloud::pages::{Answer, Presentation, data, done, invalid, redirect, show};
    use acloud::prelude::*;

    use crate::books::Books;
    use crate::change;
    use crate::change::MOST_SELECTED;
    use crate::colleagues;
    use crate::contacted;
    use crate::details;
    use crate::events;
    use crate::hidden;
    use crate::inputs::*;
    use crate::journal::Step;
    use crate::labels;
    use crate::language::refuse;
    use crate::list::{self, ListQuery};
    use crate::person::{self, Draft, Edit, Saved};
    use crate::photos;
    use crate::prefs::{self, Prefs};
    use crate::rest::reached;
    use crate::views::{self, Frame};

    #[get("/")]
    fn people(query: Query<ListQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let frame = Frame::load(&books, &me()?.id)?;
        let query = ListQuery {
            book: books
                .by_id(&query.book)
                .map(|book| book.held.id.clone())
                .unwrap_or_default(),
            ..query.0.clone()
        };
        let found = list::find(&books, &frame.prefs, &query)?;
        let seen = found.rows.iter().filter(|row| row.photo).map(|row| row.id);
        let faces = photos::faces(&seen.collect::<Vec<Id>>())?;
        let page = views::People {
            colleagues: colleagues::beside(&query)?,
            found,
            query,
            frame,
        };
        let answer = photos::with_faces(show(&page)?, &faces);
        Ok(books.watched(&page.query.book, answer, &["frame", "found"]))
    }

    #[get("/ids")]
    fn all_ids(query: Query<ListQuery>) -> Result<Answer> {
        data(&list::ids(&Books::load()?, &query, MOST_SELECTED)?)
    }

    #[get("/often")]
    fn often() -> Result<Answer> {
        let books = Books::load()?;
        let (circle, faces) = contacted::often(&books, &me()?.id)?;
        let page = views::Often {
            frame: Frame::load(&books, &me()?.id)?,
            circle,
        };
        Ok(photos::with_faces(show(&page)?, &faces))
    }

    #[get("/others")]
    fn others() -> Result<Answer> {
        let books = Books::load()?;
        show(&views::Others {
            frame: Frame::load(&books, &me()?.id)?,
            circle: contacted::others(&books, &me()?.id)?,
        })
    }

    #[get("/directory")]
    fn directory(query: Query<DirectoryQuery>) -> Result<Answer> {
        show(&views::Directory {
            frame: Frame::load(&Books::load()?, &me()?.id)?,
            people: colleagues::listed(&query.q)?,
            q: query.0.q,
        })
    }

    #[get("/directory/{id}")]
    fn directory_card(id: String) -> Result<Answer> {
        let books = Books::load()?;
        show(&views::DirectoryCard {
            frame: Frame::load(&books, &me()?.id)?,
            card: colleagues::card(&books, &id)?,
        })
    }

    #[get("/addresses")]
    fn addresses(query: Query<AddressQuery>) -> Result<Answer> {
        data(&contacted::addresses(
            &Books::load()?,
            &query.label,
            &query.ids(),
        )?)
    }

    #[get("/c/{id}/numbers")]
    fn numbers(id: Id) -> Result<Answer> {
        data(&contacted::numbers(&Books::load()?, &me()?.id, id)?)
    }

    #[get("/person")]
    fn by_key(query: Query<KeyQuery>) -> Result<Answer> {
        let books = Books::load()?;
        match change::by_uid(&books, &query.book, &query.uid) {
            Err(error) if error.kind() == ErrorKind::NotFound => opened(&books, None),
            found => Ok(redirect(format!("/c/{}", found?))),
        }
    }

    #[get("/new")]
    fn new_person(query: Query<NewQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let answer = show(&views::EditPerson {
            frame: Frame::load(&books, &me()?.id)?,
            person: None,
            label: query.label.clone(),
            book: query.book.clone(),
            name: query.name.clone(),
            picture: query.picture.clone(),
        })?;
        Ok(photos::with_picked(answer, &query.picture))
    }

    #[get("/c/{id}")]
    fn person_page(id: Id) -> Result<Answer> {
        let books = Books::load()?;
        opened(&books, person::find(&books, id)?)
    }

    fn opened(books: &Books, person: Option<person::Shown>) -> Result<Answer> {
        let frame = Frame::load(books, &me()?.id)?;
        let colleague = match &person {
            Some(person) => colleagues::behind(&person.addresses())?,
            None => None,
        };
        let page = views::Person {
            frame,
            person,
            colleague,
        };
        let answer = show(&page)?;
        let (book, answer) = match &page.person {
            Some(person) => (person.book.as_str(), with_photo(books, person.id, answer)?),
            None => ("", answer),
        };
        Ok(books.watched(book, answer, &["frame", "person"]))
    }

    fn with_photo(books: &Books, id: Id, answer: Answer) -> Result<Answer> {
        Ok(match person::photo(books, id)? {
            Some(blob) => answer.file("photo", &blob, Presentation::Inline),
            None => answer,
        })
    }

    #[get("/c/{id}/edit")]
    fn edit_page(id: Id, query: Query<PictureQuery>) -> Result<Answer> {
        let books = Books::load()?;
        let found = person::find(&books, id)?;
        let Some(shown) = found.filter(|person| person.can_write) else {
            return Ok(redirect(format!("/c/{id}")));
        };
        let answer = show(&views::EditPerson {
            frame: Frame::load(&books, &me()?.id)?,
            person: Some(shown),
            label: String::new(),
            book: String::new(),
            name: String::new(),
            picture: query.picture.clone(),
        })?;
        with_photo(&books, id, photos::with_picked(answer, &query.picture))
    }

    #[get("/c/{id}/history")]
    fn person_history(id: Id) -> Result<Answer> {
        data(&events::of_card(&Books::load()?, id)?)
    }

    #[post("/c")]
    fn create(input: Json<Draft>) -> Result<Answer> {
        data(&person::create(&Books::load()?, &input)?)
    }

    #[put("/c/{id}")]
    fn save(id: Id, input: Json<Edit>) -> Result<Answer> {
        match person::edit(&Books::load()?, id, &input) {
            Ok(Saved::Done) => Ok(done()),
            Ok(Saved::Clash(fields)) => Ok(invalid("conflict", fields.join(","))),
            Err(error) if matches!(error.kind(), ErrorKind::Denied | ErrorKind::NotFound) => {
                Err(refuse(
                    "This contact is gone, or you may not change it any more",
                    "Diesen Kontakt gibt es nicht mehr, oder du darfst ihn nicht mehr ändern",
                ))
            }
            Err(error) => Err(error),
        }
    }

    #[post("/many")]
    fn create_many(input: Json<ManyInput>) -> Result<Answer> {
        person::create_many(&Books::load()?, &input.book, &input.text, &input.labels)?;
        Ok(done())
    }

    #[put("/star")]
    fn star(input: Json<StarInput>) -> Result<Answer> {
        let step = Step::again(if input.on { "starred" } else { "unstarred" }, &input.step)?;
        let left = person::star(&Books::load()?, &step, &input.ids, input.on)?.left;
        reached((!left.is_empty()).then_some(StarInput {
            ids: left,
            step: step.id,
            on: input.on,
        }))
    }

    #[put("/hidden")]
    fn hide(input: Json<StarInput>) -> Result<Answer> {
        hidden::set(&Books::load()?, &me()?.id, &input.ids, input.on)?;
        Ok(done())
    }

    #[post("/details")]
    fn add_detail(input: Json<DetailInput>) -> Result<Answer> {
        details::add(&Books::load()?, input.id, &input.label, &input.address)?;
        Ok(done())
    }

    #[post("/details/dismiss")]
    fn dismiss_detail(input: Json<DetailInput>) -> Result<Answer> {
        details::dismiss(&Books::load()?, &me()?.id, input.id, &input.address)?;
        Ok(done())
    }

    #[post("/delete")]
    fn remove(input: Json<IdsInput>) -> Result<Answer> {
        let step = Step::again("deleted", &input.step)?;
        let left = person::delete(&Books::load()?, &step, &input.ids)?.left;
        reached((!left.is_empty()).then_some(IdsInput {
            ids: left,
            step: step.id,
        }))
    }

    #[post("/move")]
    fn relocate(input: Json<MoveInput>) -> Result<Answer> {
        let step = Step::again(if input.copy { "copied" } else { "moved" }, &input.step)?;
        let books = Books::load()?;
        let left = person::relocate(&books, &step, &input.ids, &input.book, input.copy)?.left;
        reached((!left.is_empty()).then(|| MoveInput {
            ids: left,
            step: step.id,
            ..input.0.clone()
        }))
    }

    #[put("/labels/apply")]
    fn apply_labels(input: Json<LabelsInput>) -> Result<Answer> {
        let step = Step::again("labelled", &input.step)?;
        let books = Books::load()?;
        let left = labels::put(&books, &step, &input.ids, &input.add, &input.remove)?.left;
        reached((!left.is_empty()).then(|| LabelsInput {
            ids: left,
            step: step.id,
            ..input.0.clone()
        }))
    }

    #[post("/labels")]
    fn create_label(input: Json<NameInput>) -> Result<Answer> {
        labels::create(&me()?.id, &input.name)?;
        Ok(done())
    }

    #[put("/labels")]
    fn rename_label(input: Json<RenameInput>) -> Result<Answer> {
        let step = Step::again("label_renamed", &input.step)?;
        let is_done = labels::rename(&Books::load()?, &step, &input.from, &input.name)?;
        reached((!is_done).then(|| RenameInput {
            step: step.id,
            ..input.0.clone()
        }))
    }

    #[delete("/labels")]
    fn delete_label(input: Json<LabelGone>) -> Result<Answer> {
        let action = if input.contacts {
            "deleted"
        } else {
            "label_deleted"
        };
        let step = Step::again(action, &input.step)?;
        let is_done = labels::delete(&Books::load()?, &step, &input.name, input.contacts)?;
        reached((!is_done).then(|| LabelGone {
            step: step.id,
            ..input.0.clone()
        }))
    }

    #[put("/prefs")]
    fn save_prefs(input: Json<Prefs>) -> Result<Answer> {
        prefs::save(&me()?.id, &input)?;
        Ok(done())
    }
}
