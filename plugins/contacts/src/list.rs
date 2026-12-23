use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Books;
use crate::mirror::ids_json;
use crate::prefs::Prefs;
use crate::text;

pub const AT_ONCE: i64 = 100;
const MOST_IDS: i64 = 1000;

#[data]
#[derive(Clone, Default, PartialEq)]
pub struct ListQuery {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub view: String,
    #[serde(default)]
    pub page: i64,
}

#[data]
#[derive(Clone)]
pub struct Row {
    pub id: Id,
    pub name: String,
    pub company: String,
    pub job: String,
    pub email: String,
    pub phone: String,
    pub city: String,
    pub labels: Vec<String>,
    pub starred: bool,
    pub book: String,
    pub birthday: String,
    pub photo: bool,
}

#[data]
pub struct Letter {
    pub letter: String,
    pub page: i64,
}

#[data]
pub struct Found {
    pub rows: Vec<Row>,
    pub total: i64,
    pub page: i64,
    pub pages: i64,
    pub letters: Vec<Letter>,
}

type Raw = (
    Id,
    Id,
    String,
    String,
    String,
    String,
    String,
    String,
    Json<Vec<String>>,
    bool,
    Option<i32>,
    Option<i32>,
    Option<Id>,
    i64,
);

const ROWS: &str = "WITH chosen AS (
      SELECT id, count(*) OVER () AS total, row_number() OVER (ORDER BY
          CASE WHEN $4 = '' THEN 0 WHEN starts_with(first, $4) OR starts_with(last, $4) THEN 0
               WHEN strpos(first, $4) > 0 THEN 1 ELSE 2 END,
          starred DESC,
          CASE WHEN $6 THEN last ELSE first END COLLATE \"C\", id) AS place
      FROM card
      WHERE mirror IN (SELECT value::bigint FROM jsonb_array_elements_text($1))
        AND ($2 = '' OR EXISTS (SELECT 1 FROM jsonb_array_elements_text(labels) l WHERE l.value = $2))
        AND (NOT $3 OR starred)
        AND ($4 = '' OR strpos(haystack, $4) > 0)
        AND ($5 = '[]' OR NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($5) w
                        WHERE strpos(haystack, w.value) = 0))
      ORDER BY place LIMIT $7 OFFSET $8)
    SELECT c.id, mirror, name, company, job, email, phone, city, labels, starred,
        birthday, birth_year, photo, total
    FROM chosen JOIN card c ON c.id = chosen.id ORDER BY place";

const LETTERS_FIRST: &str = "SELECT letter_first, count(*) FROM card
    WHERE NOT starred AND mirror IN (SELECT value::bigint FROM jsonb_array_elements_text($1))
    GROUP BY letter_first ORDER BY min(first COLLATE \"C\")";

const LETTERS_LAST: &str = "SELECT letter_last, count(*) FROM card
    WHERE NOT starred AND mirror IN (SELECT value::bigint FROM jsonb_array_elements_text($1))
    GROUP BY letter_last ORDER BY min(last COLLATE \"C\")";

fn shown_day(day: Option<i32>, year: Option<i32>) -> String {
    match (day, year) {
        (Some(day), Some(year)) => format!("{year:04}-{:02}-{:02}", day / 100, day % 100),
        (Some(day), None) => format!("--{:02}-{:02}", day / 100, day % 100),
        _ => String::new(),
    }
}

fn shown(books: &Books, raw: Raw) -> Result<Row> {
    Ok(Row {
        id: raw.0,
        book: books.by_mirror(raw.1)?.held.id.clone(),
        name: raw.2,
        company: raw.3,
        job: raw.4,
        email: raw.5,
        phone: raw.6,
        city: raw.7,
        labels: raw.8.0,
        starred: raw.9,
        birthday: shown_day(raw.10, raw.11),
        photo: raw.12.is_some(),
    })
}

fn letters(mirrors: &[Id], by_last: bool, starred: i64) -> Result<Vec<Letter>> {
    let text = if by_last { LETTERS_LAST } else { LETTERS_FIRST };
    let counts: Vec<(String, i64)> = statement(text).bind(ids_json(mirrors)).rows()?;
    let mut before = starred;
    let shown = counts.into_iter().map(|(letter, count)| {
        let page = before / AT_ONCE;
        before += count;
        Letter { letter, page }
    });
    Ok(shown.collect())
}

fn starred(mirrors: &[Id]) -> Result<i64> {
    let row: Option<(i64,)> = statement(
        "SELECT count(*) FROM card
         WHERE starred AND mirror IN (SELECT value::bigint FROM jsonb_array_elements_text($1))",
    )
    .bind(ids_json(mirrors))
    .one()?;
    Ok(row.map_or(0, |(count,)| count))
}

fn raw(books: &Books, query: &ListQuery, by_last: bool, limit: i64) -> Result<Vec<Raw>> {
    let words = text::words(&query.q);
    let longest = words.iter().max_by_key(|word| word.len());
    let others: Vec<&String> = words.iter().filter(|word| Some(*word) != longest).collect();
    statement(ROWS)
        .bind(ids_json(&books.within(Some(&query.book))?))
        .bind(query.label.clone())
        .bind(query.view == "starred")
        .bind(longest.cloned().unwrap_or_default())
        .bind(Json(json!(others)))
        .bind(by_last)
        .bind(limit)
        .bind(query.page.max(0) * AT_ONCE)
        .rows()
}

pub fn find(books: &Books, prefs: &Prefs, query: &ListQuery) -> Result<Found> {
    let by_last = prefs.sort == "last";
    let mut query = query.clone();
    let mut found = raw(books, &query, by_last, AT_ONCE)?;
    if found.is_empty() && query.page > 0 {
        query.page = 0;
        found = raw(books, &query, by_last, AT_ONCE)?;
    }
    let total = found.first().map_or(0, |row| row.13);
    let is_plain = query.q.trim().is_empty() && query.label.is_empty() && query.view.is_empty();
    let letters = if is_plain && total > AT_ONCE {
        let mirrors = books.within(Some(&query.book))?;
        letters(&mirrors, by_last, starred(&mirrors)?)?
    } else {
        Vec::new()
    };
    let rows = found.into_iter().map(|row| shown(books, row));
    Ok(Found {
        rows: rows.collect::<Result<_>>()?,
        total,
        page: query.page.max(0),
        pages: total.div_euclid(AT_ONCE) + i64::from(total % AT_ONCE > 0),
        letters,
    })
}

pub fn ids(books: &Books, query: &ListQuery) -> Result<Vec<Id>> {
    let query = ListQuery {
        page: 0,
        ..query.clone()
    };
    let rows = raw(books, &query, false, MOST_IDS)?;
    Ok(rows.into_iter().map(|row| row.0).collect())
}

pub fn every_id(books: &Books, query: &ListQuery) -> Result<Vec<Id>> {
    let mut query = ListQuery {
        page: 0,
        ..query.clone()
    };
    let mut found = Vec::new();
    loop {
        let rows = raw(books, &query, false, MOST_IDS)?;
        let is_full = i64::try_from(rows.len())? == MOST_IDS;
        found.extend(rows.into_iter().map(|row| row.0));
        if !is_full {
            return Ok(found);
        }
        query.page += MOST_IDS / AT_ONCE;
    }
}
