use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::shell::AgendaEntry;

use crate::books::Books;
use crate::dates::{DAY, Date, Yearly};
use crate::language::german;
use crate::text::id_list;

const MOST_DAYS: i64 = 800;
const EARLIEST_MIDNIGHT: Duration = Duration::from_secs(13 * 3600);

#[acloud::data]
pub struct Birthday {
    pub contact: Id,
    pub book: String,
    pub uid: String,
    pub name: String,
    pub date: String,
    pub age: Option<i64>,
}

pub fn between(books: &Books, from: Date, to: Date) -> Result<Vec<Birthday>> {
    if to < from || to.number() - from.number() > MOST_DAYS {
        return Err(Error::invalid("use a range of at most 800 days"));
    }
    let rows: Vec<(Id, i64, String, String, i32, Option<i32>)> = statement(
        "SELECT id, scope, uid, name, birthday, birth_year FROM card
         WHERE birthday IS NOT NULL
           AND scope = ANY(cast(cast($1 AS text) AS bigint[])) LIMIT 5000",
    )
    .bind(id_list(&books.scopes()))
    .rows()?;
    let mut found = Vec::new();
    for (contact, scope, uid, name, day, year) in rows {
        let (month, day) = (u32::try_from(day / 100)?, u32::try_from(day % 100)?);
        let yearly = Yearly {
            year: year.map(i64::from),
            month,
            day,
        };
        for (date, age) in yearly.within(from, to) {
            found.push(Birthday {
                contact,
                book: books.by_scope(scope)?.held.id.clone(),
                uid: uid.clone(),
                name: name.clone(),
                date: date.to_string(),
                age: age.filter(|age| *age > 0),
            });
        }
    }
    found.sort_by(|a, b| (&a.date, &a.name).cmp(&(&b.date, &b.name)));
    Ok(found)
}

fn detail(age: Option<i64>) -> String {
    match (german(), age) {
        (true, Some(age)) => format!("Geburtstag, wird {age}"),
        (true, None) => "Geburtstag".to_owned(),
        (false, Some(age)) => format!("Birthday, turns {age}"),
        (false, None) => "Birthday".to_owned(),
    }
}

pub fn agenda(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
    let books = Books::load()?;
    let first = Date::of(start.plus(EARLIEST_MIDNIGHT));
    let last = Date::of(end.plus(EARLIEST_MIDNIGHT).minus(DAY));
    let last = last.max(first).min(Date::of(start.plus(DAY * 30)));
    let begins = |date: &str| {
        let days = Date::parse(date)?.number() - first.number();
        let days = u32::try_from(days).ok()?;
        (first != last).then(|| start.plus(DAY * days))
    };
    let found = between(&books, first, last)?.into_iter();
    let shown = found.take(usize::try_from(limit)?).map(|one| AgendaEntry {
        about: Subject::new("contact", one.contact),
        starts_at: begins(&one.date),
        title: one.name,
        detail: detail(one.age),
        path: format!("/c/{}", one.contact),
    });
    Ok(shown.collect())
}
