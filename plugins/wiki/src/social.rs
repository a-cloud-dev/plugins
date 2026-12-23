use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::tables::{NewPageLabel, PageLabel};

pub const REACTIONS: [&str; 6] = ["👍", "❤️", "🎉", "😄", "🤔", "👀"];
const MOST_LABELS: usize = 20;
const MOST_LABEL: usize = 40;

#[data]
pub struct ReactionRow {
    pub emoji: String,
    pub count: i64,
    pub mine: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Star,
    Watch,
}

impl Mark {
    pub fn name(self) -> String {
        match self {
            Self::Star => "star",
            Self::Watch => "watch",
        }
        .to_owned()
    }

    pub fn read(name: &str) -> Result<Self> {
        match name {
            "star" => Ok(Self::Star),
            "watch" => Ok(Self::Watch),
            _ => Err(Error::not_found()),
        }
    }
}

fn clean_label(raw: &str) -> Option<String> {
    let plain = raw.trim().trim_start_matches('#').to_lowercase();
    let words: Vec<&str> = plain.split_whitespace().collect();
    let label = words.join("-").replace(',', "");
    (!label.is_empty() && label.chars().count() <= MOST_LABEL).then_some(label)
}

pub fn labels(page: Id) -> Result<Vec<String>> {
    let rows = PageLabel::query()
        .filter(PageLabel::PAGE.eq(page))
        .order_by(PageLabel::LABEL)
        .all()?;
    Ok(rows.into_iter().map(|row| row.label).collect())
}

pub fn set_labels(access: &Access, page: Id, wanted: &[String]) -> Result<()> {
    access.editable(page)?;
    let mut clean: Vec<String> = wanted.iter().filter_map(|one| clean_label(one)).collect();
    clean.sort();
    clean.dedup();
    if clean.len() > MOST_LABELS {
        return Err(refuse(
            "Use at most 20 labels",
            "Nimm höchstens 20 Stichwörter",
        ));
    }
    statement("DELETE FROM page_label WHERE page = $1")
        .bind(page)
        .execute()?;
    PageLabel::insert_all(clean.into_iter().map(|label| NewPageLabel { page, label }))?;
    crate::live::text_changed(page)
}

pub fn known_labels(access: &Access, space: Option<Id>) -> Result<Vec<String>> {
    let rows: Vec<(String, i64)> = access
        .ask(crate::visible!(
            "SELECT l.label, count(*) FROM page_label l JOIN wiki_page p ON p.id = l.page
             WHERE ($5::bigint IS NULL OR p.space = $5) AND p.state = 'current' AND ",
            crate::may_see!(),
            " GROUP BY l.label ORDER BY count(*) DESC, l.label LIMIT 200"
        ))
        .bind(space)
        .rows()?;
    Ok(rows.into_iter().map(|(label, _)| label).collect())
}

pub fn reactions(page: Id, me: &str) -> Result<Vec<ReactionRow>> {
    let rows: Vec<(String, i64, bool)> = statement(
        "SELECT emoji, count(*), bool_or(person = $2) FROM reaction WHERE page = $1 GROUP BY emoji",
    )
    .bind(page)
    .bind(me.to_owned())
    .rows()?;
    let shown = REACTIONS.iter().map(|emoji| {
        let found = rows.iter().find(|(name, _, _)| name == emoji);
        ReactionRow {
            emoji: (*emoji).to_owned(),
            count: found.map_or(0, |(_, count, _)| *count),
            mine: found.is_some_and(|(_, _, mine)| *mine),
        }
    });
    Ok(shown.collect())
}

pub fn react(access: &Access, page: Id, emoji: &str, on: bool) -> Result<()> {
    access.page(page, Role::View)?;
    if !REACTIONS.contains(&emoji) {
        return Err(refuse(
            "Pick one of the reactions",
            "Wähle eine der Reaktionen",
        ));
    }
    let text = if on {
        "INSERT INTO reaction (page, person, emoji) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM reaction WHERE page = $1 AND person = $2 AND emoji = $3"
    };
    statement(text)
        .bind(page)
        .bind(access.me().to_owned())
        .bind(emoji.to_owned())
        .execute()?;
    crate::live::text_changed(page)
}

pub fn mark_page(access: &Access, page: Id, mark: Mark, on: bool) -> Result<()> {
    access.page(page, Role::View)?;
    if !on {
        statement("DELETE FROM page_mark WHERE page = $1 AND person = $2 AND kind = $3")
            .bind(page)
            .bind(access.me().to_owned())
            .bind(mark.name())
            .execute()?;
        return Ok(());
    }
    statement(
        "INSERT INTO page_mark (page, person, kind, created_at) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
    )
    .bind(page)
    .bind(access.me().to_owned())
    .bind(mark.name())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn mark_space(access: &Access, space: Id, mark: Mark, on: bool) -> Result<()> {
    access.require_space(space, Role::View)?;
    if !on {
        statement("DELETE FROM space_mark WHERE space = $1 AND person = $2 AND kind = $3")
            .bind(space)
            .bind(access.me().to_owned())
            .bind(mark.name())
            .execute()?;
        return Ok(());
    }
    statement(
        "INSERT INTO space_mark (space, person, kind, created_at) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
    )
    .bind(space)
    .bind(access.me().to_owned())
    .bind(mark.name())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn news_since(page: Id, me: &str) -> Result<Option<i32>> {
    let found: Option<(Option<i32>, Option<bool>)> = statement(
        "SELECT max(v.number) FILTER (WHERE v.created_at <= s.visited_at),
                bool_or(v.created_at > s.visited_at AND v.author <> $2)
         FROM page_version v JOIN visit s ON s.page = v.page AND s.person = $2 WHERE v.page = $1",
    )
    .bind(page)
    .bind(me.to_owned())
    .one()?;
    Ok(found.and_then(|(seen, news)| seen.filter(|_| news == Some(true))))
}

pub fn record_visit(page: Id, me: &str) -> Result<i64> {
    let now = Timestamp::now();
    let seen = statement(
        "UPDATE visit SET visited_at = $3, visits = visits + 1 WHERE page = $1 AND person = $2",
    )
    .bind(page)
    .bind(me.to_owned())
    .bind(now)
    .execute()?;
    if seen == 0 {
        statement(
            "INSERT INTO visit (page, person, visited_at, visits) VALUES ($1, $2, $3, 1) ON CONFLICT DO NOTHING",
        )
        .bind(page)
        .bind(me.to_owned())
        .bind(now)
        .execute()?;
    }
    let found: Option<(i64,)> = statement("SELECT count(*) FROM visit WHERE page = $1")
        .bind(page)
        .one()?;
    Ok(found.map_or(0, |(count,)| count))
}

pub fn forget_person(person: &str) -> Result<()> {
    let person = person.to_owned();
    for text in [
        "DELETE FROM draft WHERE person = $1",
        "DELETE FROM visit WHERE person = $1",
        "DELETE FROM page_mark WHERE person = $1",
        "DELETE FROM space_mark WHERE person = $1",
        "DELETE FROM reaction WHERE person = $1",
    ] {
        statement(text).bind(person.clone()).execute()?;
    }
    Ok(())
}
