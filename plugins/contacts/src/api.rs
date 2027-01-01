#[acloud::export(version = "1.3.0")]
pub mod api {
    use acloud::prelude::*;

    use crate::birthdays;
    use crate::books::Books;
    use crate::dates::Date;
    use crate::{lookup, reached};

    pub struct Birthday {
        pub contact: Id,
        pub book: String,
        pub uid: String,
        pub name: String,
        pub date: String,
        pub age: Option<i64>,
    }

    pub struct BirthdayPage {
        pub birthdays: Vec<Birthday>,
        pub next: Option<String>,
    }

    pub struct Person {
        pub name: String,
        pub address: String,
    }

    pub fn find(words: String, how_many: u32) -> Result<Vec<Person>> {
        let found = lookup::find(
            &Books::load()?,
            &me()?.id,
            &words,
            usize::try_from(how_many)?,
        )?;
        let shown = found.into_iter().map(|one| Person {
            name: one.name,
            address: one.address,
        });
        Ok(shown.collect())
    }

    pub fn known(addresses: Vec<String>) -> Result<Vec<String>> {
        lookup::known(&Books::load()?, addresses)
    }

    pub fn wrote(to: Vec<Person>) -> Result<()> {
        let to = to.into_iter().map(|one| (one.name, one.address));
        reached::wrote(&me()?.id, &to.collect::<Vec<_>>())
    }

    pub fn heard(address: String, text: String) -> Result<()> {
        reached::heard(&Books::load()?, &me()?.id, &address, &text)
    }

    pub fn birthdays(from: String, to: String) -> Result<Vec<Birthday>> {
        birthdays_from(from, to, None).map(|page| page.birthdays)
    }

    pub fn birthdays_from(from: String, to: String, next: Option<String>) -> Result<BirthdayPage> {
        let read = |text: &str| {
            Date::parse(text).ok_or_else(|| Error::invalid("a day is written like 2026-12-24"))
        };
        let after = next.map_or(Ok(0), |next| next.parse());
        let after = after.map_err(|_| Error::invalid("next is what the page before gave"))?;
        let page = birthdays::page(&Books::load()?, (read(&from)?, read(&to)?), after)?;
        let shown = page.found.into_iter().map(|one| Birthday {
            contact: one.contact,
            book: one.book,
            uid: one.uid,
            name: one.name,
            date: one.date,
            age: one.age,
        });
        Ok(BirthdayPage {
            birthdays: shown.collect(),
            next: page.next.map(|id| id.to_string()),
        })
    }
}
