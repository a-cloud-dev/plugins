#[acloud::export(version = "1.1.0")]
pub mod api {
    use acloud::prelude::*;

    use crate::birthdays;
    use crate::books::Books;
    use crate::dates::Date;
    use crate::lookup;

    pub struct Birthday {
        pub contact: Id,
        pub book: String,
        pub uid: String,
        pub name: String,
        pub date: String,
        pub age: Option<i64>,
    }

    pub struct Person {
        pub name: String,
        pub address: String,
    }

    pub fn find(words: String, how_many: u32) -> Result<Vec<Person>> {
        let found = lookup::find(&Books::at_once()?, &words, usize::try_from(how_many)?)?;
        let shown = found.into_iter().map(|one| Person {
            name: one.name,
            address: one.address,
        });
        Ok(shown.collect())
    }

    pub fn known(addresses: Vec<String>) -> Result<Vec<String>> {
        lookup::known(&Books::at_once()?, addresses)
    }

    pub fn birthdays(from: String, to: String) -> Result<Vec<Birthday>> {
        let read = |text: &str| {
            Date::parse(text).ok_or_else(|| Error::invalid("a day is written like 2026-12-24"))
        };
        let found = birthdays::between(&Books::seen()?, read(&from)?, read(&to)?)?;
        let shown = found.into_iter().map(|one| Birthday {
            contact: one.contact,
            book: one.book,
            uid: one.uid,
            name: one.name,
            date: one.date,
            age: one.age,
        });
        Ok(shown.collect())
    }
}
