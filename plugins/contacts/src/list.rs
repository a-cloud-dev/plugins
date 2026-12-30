use acloud::db::{Statement, statement};
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::books::Books;
use crate::hidden;
use crate::prefs::Prefs;
use crate::tally::{self, Counted};
use crate::text;
use crate::text::id_list;

pub const AT_ONCE: i64 = 100;
const IDS_AT_ONCE: usize = 20_000;
pub const EVERYONE: &str = "everyone";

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
    i64,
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

macro_rules! listed {
    () => {
        "WITH matching AS MATERIALIZED (
      SELECT id, starred, CASE WHEN $6 THEN last ELSE first END AS place,
          CASE WHEN $4 = '' OR starts_with(first, $4) OR starts_with(last, $4) THEN 0
               WHEN strpos(first, $4) > 0 THEN 1 ELSE 2 END AS near
      FROM card
      WHERE scope = ANY(cast(cast($1 AS text) AS bigint[]))
        AND ($2 = '' OR EXISTS (SELECT 1 FROM jsonb_array_elements_text(labels) l WHERE l.value = $2))
        AND (NOT $3 OR starred)
        AND ($4 = '' OR strpos(haystack, $4) > 0)
        AND ($5 = '[]' OR NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($5) w
                        WHERE strpos(haystack, w.value) = 0))
        AND ($9 = 'all' OR ($9 = 'only') = (id IN (SELECT card FROM hidden WHERE person = $10)))),
    chosen AS (SELECT * FROM matching
      ORDER BY near, starred DESC, place COLLATE \"C\", id LIMIT $7 OFFSET $8)
    SELECT c.id, scope, name, company, job, email, phone, city, labels, c.starred,
        birthday, birth_year, photo, (SELECT count(*) FROM matching)
    FROM chosen JOIN card c ON c.id = chosen.id
    ORDER BY near, chosen.starred DESC, place COLLATE \"C\", c.id"
    };
}

const ROWS: &str = listed!();
const IDS: &str = concat!(
    "SELECT coalesce(string_agg(found.id::text, ','), '') FROM (",
    listed!(),
    ") found"
);

macro_rules! ordered {
    ($key:literal) => {
        concat!(
            "WITH chosen AS (
              SELECT found.id, row_number() OVER (
                ORDER BY found.starred DESC, found.place COLLATE \"C\", found.id) AS place
              FROM tally t, LATERAL (SELECT id, starred, ",
            $key,
            " AS place FROM card
                WHERE scope = t.scope AND starred = (t.kind = 'starred')
                  AND id NOT IN (SELECT card FROM hidden WHERE person = $3)
                ORDER BY ",
            $key,
            " COLLATE \"C\", id LIMIT $4 + $5) found
              WHERE t.scope = ANY(cast(cast($1 AS text) AS bigint[]))
                AND t.kind IN ('starred', CASE WHEN $2 THEN '' ELSE 'all' END)
              ORDER BY place LIMIT $4 OFFSET $5)
            SELECT c.id, scope, c.name, company, job, email, phone, city, labels, starred,
                birthday, birth_year, photo, $6::bigint
            FROM chosen JOIN card c ON c.id = chosen.id ORDER BY place"
        )
    };
}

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
        book: books.by_scope(raw.1)?.held.id.clone(),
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

fn letters(scopes: &[i64], by_last: bool) -> Result<Vec<Letter>> {
    let kind = if by_last { "last" } else { "first" };
    let mut counted = tally::of(scopes, &["starred", kind])?;
    for less in hidden::counted(&me()?.id, scopes, by_last)? {
        let place = counted.iter_mut().find(|one| {
            let same_kind = (one.kind == "starred") == (less.kind == "starred");
            one.scope == less.scope && same_kind && one.name == less.name
        });
        if let Some(place) = place {
            place.count -= less.count;
        }
    }
    counted.retain(|one| one.count > 0);
    let (starred, letters): (Vec<Counted>, Vec<Counted>) =
        counted.into_iter().partition(|one| one.kind == "starred");
    let mut before = tally::total(&starred);
    let mut shown: Vec<Letter> = Vec::new();
    for one in letters {
        if shown.iter().all(|known| known.letter != one.name) {
            let page = before / AT_ONCE;
            shown.push(Letter {
                letter: one.name,
                page,
            });
        }
        before += one.count;
    }
    Ok(shown)
}

fn hidden_ones(query: &ListQuery) -> &'static str {
    match query.view.as_str() {
        "hidden" => "only",
        EVERYONE => "all",
        _ if !query.q.trim().is_empty() => "all",
        _ => "none",
    }
}

fn chosen(
    text: &'static str,
    books: &Books,
    query: &ListQuery,
    by_last: bool,
    limit: i64,
) -> Result<Statement> {
    let words = text::words(&query.q);
    let longest = words.iter().max_by_key(|word| word.len());
    let others: Vec<&String> = words.iter().filter(|word| Some(*word) != longest).collect();
    let found = statement(text)
        .bind(id_list(&books.within(Some(&query.book))?))
        .bind(query.label.clone())
        .bind(query.view == "starred")
        .bind(longest.cloned().unwrap_or_default())
        .bind(Json(json!(others)))
        .bind(by_last)
        .bind(limit)
        .bind(query.page.max(0) * AT_ONCE)
        .bind(hidden_ones(query).to_owned())
        .bind(me()?.id);
    Ok(found)
}

fn raw(books: &Books, query: &ListQuery, by_last: bool, limit: i64) -> Result<Vec<Raw>> {
    chosen(ROWS, books, query, by_last, limit)?.rows()
}

fn counted(scopes: &[i64], only_starred: bool) -> Result<i64> {
    let kinds = if only_starred {
        &["starred"][..]
    } else {
        &["all", "starred"]
    };
    let hidden = hidden::counted(&me()?.id, scopes, false)?.into_iter();
    let hidden = hidden.filter(|one| !only_starred || one.kind == "starred");
    let hidden: i64 = hidden.map(|one| one.count).sum();
    Ok(tally::total(&tally::of(scopes, kinds)?) - hidden)
}

fn in_order(books: &Books, query: &mut ListQuery, by_last: bool) -> Result<Vec<Raw>> {
    let scopes = books.within(Some(&query.book))?;
    let only_starred = query.view == "starred";
    let total = counted(&scopes, only_starred)?;
    if query.page.max(0) * AT_ONCE >= total {
        query.page = 0;
    }
    let text = if by_last {
        statement(ordered!("last"))
    } else {
        statement(ordered!("first"))
    };
    text.bind(id_list(&scopes))
        .bind(only_starred)
        .bind(me()?.id)
        .bind(AT_ONCE)
        .bind(query.page.max(0) * AT_ONCE)
        .bind(total)
        .rows()
}

fn is_whole(query: &ListQuery) -> bool {
    query.q.trim().is_empty()
        && query.label.is_empty()
        && matches!(query.view.as_str(), "" | "starred")
}

pub fn find(books: &Books, prefs: &Prefs, query: &ListQuery) -> Result<Found> {
    let by_last = prefs.sort == "last";
    let mut query = query.clone();
    let mut found = if is_whole(&query) {
        in_order(books, &mut query, by_last)?
    } else {
        raw(books, &query, by_last, AT_ONCE)?
    };
    if found.is_empty() && query.page > 0 {
        query.page = 0;
        found = raw(books, &query, by_last, AT_ONCE)?;
    }
    let total = found.first().map_or(0, |row| row.13);
    let is_plain = query.q.trim().is_empty() && query.label.is_empty() && query.view.is_empty();
    let letters = if is_plain && total > AT_ONCE {
        let scopes = books.within(Some(&query.book))?;
        letters(&scopes, by_last)?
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

pub fn ids(books: &Books, query: &ListQuery, most: usize) -> Result<Vec<Id>> {
    let query = ListQuery {
        page: 0,
        ..query.clone()
    };
    let row: Option<(String,)> = chosen(IDS, books, &query, false, i64::try_from(most)?)?.one()?;
    let (ids,) = row.unwrap_or_default();
    Ok(ids.split(',').filter_map(|id| id.parse().ok()).collect())
}

pub fn every_id(books: &Books, query: &ListQuery) -> Result<Vec<Id>> {
    let scopes = id_list(&books.within(Some(&query.book))?);
    let mut found = Vec::new();
    loop {
        let (ids,): (String,) = statement(
            "SELECT coalesce(string_agg(id::text, ',' ORDER BY first COLLATE \"C\", id), '')
             FROM (SELECT id, first FROM card
               WHERE scope = ANY(cast(cast($1 AS text) AS bigint[]))
                 AND ($2 = '' OR EXISTS (SELECT 1 FROM jsonb_array_elements_text(labels) l WHERE l.value = $2))
                 AND ($5 OR id NOT IN (SELECT card FROM hidden WHERE person = $6))
               ORDER BY first COLLATE \"C\", id LIMIT $3 OFFSET $4) portion",
        )
        .bind(scopes.clone())
        .bind(query.label.clone())
        .bind(i64::try_from(IDS_AT_ONCE)?)
        .bind(i64::try_from(found.len())?)
        .bind(query.view == EVERYONE)
        .bind(me()?.id)
        .one()?
        .unwrap_or_default();
        let before = found.len();
        found.extend(ids.split(',').filter_map(|id| id.parse::<Id>().ok()));
        if found.len() - before < IDS_AT_ONCE {
            return Ok(found);
        }
    }
}
