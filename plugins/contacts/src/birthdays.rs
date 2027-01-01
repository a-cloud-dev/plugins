use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json;
use acloud::shell::AgendaEntry;

use crate::books::Books;
use crate::dates::{DAY, Date, Yearly};
use crate::language::german;
use crate::text::id_list;

const MOST_DAYS: i64 = 800;
const A_YEAR: i64 = 364;
const AT_ONCE: usize = 500;
const MOST_BYTES: usize = 480 * 1024;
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

pub struct Page {
    pub found: Vec<Birthday>,
    pub next: Option<i64>,
}

impl Birthday {
    fn weight(&self) -> Result<usize> {
        Ok(serde_json::to_string(self)?.len() + 1)
    }
}

type Row = (Id, i64, String, String, i32, Option<i32>);

const PORTION: &str = "SELECT id, scope, uid, name, birthday, birth_year FROM card
    WHERE birthday IS NOT NULL AND scope = ANY(cast(cast($1 AS text) AS bigint[])) AND id > $2
      AND (cast($3 AS boolean) OR birthday = 229
        OR CASE WHEN cast($4 AS integer) <= cast($5 AS integer)
          THEN birthday BETWEEN cast($4 AS integer) AND cast($5 AS integer)
          ELSE birthday >= cast($4 AS integer) OR birthday <= cast($5 AS integer) END)
    ORDER BY id LIMIT $6";

fn day_of_year(date: Date) -> Result<i32> {
    Ok(i32::try_from(date.month * 100 + date.day)?)
}

fn portion(books: &Books, (from, to): (Date, Date), after: i64) -> Result<Vec<Row>> {
    statement(PORTION)
        .bind(id_list(&books.scopes()))
        .bind(after)
        .bind(to.number() - from.number() >= A_YEAR)
        .bind(day_of_year(from)?)
        .bind(day_of_year(to)?)
        .bind(i64::try_from(AT_ONCE)?)
        .rows()
}

fn of(books: &Books, row: Row, (from, to): (Date, Date)) -> Result<Vec<Birthday>> {
    let (contact, scope, uid, name, day, year) = row;
    let yearly = Yearly {
        year: year.map(i64::from),
        month: u32::try_from(day / 100)?,
        day: u32::try_from(day % 100)?,
    };
    let book = &books.by_scope(scope)?.held.id;
    let days = yearly.within(from, to).map(|(date, age)| Birthday {
        contact,
        book: book.clone(),
        uid: uid.clone(),
        name: name.clone(),
        date: date.to_string(),
        age: age.filter(|age| *age > 0),
    });
    Ok(days.collect())
}

fn sort(found: &mut [Birthday]) {
    found.sort_by(|a, b| (&a.date, &a.name).cmp(&(&b.date, &b.name)));
}

pub fn page(books: &Books, (from, to): (Date, Date), after: i64) -> Result<Page> {
    if to < from || to.number() - from.number() > MOST_DAYS {
        return Err(Error::invalid("use a range of at most 800 days"));
    }
    let (mut found, mut bytes, mut next) = (Vec::new(), 0, Some(after));
    'portions: while let Some(place) = next {
        let rows = portion(books, (from, to), place)?;
        let is_last = rows.len() < AT_ONCE;
        for row in rows {
            let id = row.0.get();
            let days = of(books, row, (from, to))?;
            for day in &days {
                bytes += day.weight()?;
            }
            if bytes > MOST_BYTES && !found.is_empty() {
                break 'portions;
            }
            found.extend(days);
            next = Some(id);
        }
        if is_last {
            next = None;
        }
    }
    sort(&mut found);
    Ok(Page { found, next })
}

fn between(books: &Books, from: Date, to: Date) -> Result<Vec<Birthday>> {
    let (mut found, mut next) = (Vec::new(), Some(0));
    while let Some(after) = next {
        let page = page(books, (from, to), after)?;
        found.extend(page.found);
        next = page.next;
    }
    sort(&mut found);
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
