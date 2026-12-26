use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::tables::{Comment, NewPageLabel, PageLabel};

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

pub fn clean_label(raw: &str) -> Option<String> {
    let plain = raw.trim().trim_start_matches('#').to_lowercase();
    let words: Vec<&str> = plain.split_whitespace().collect();
    let label = words.join("-").replace(',', "");
    (!label.is_empty() && label.chars().count() <= MOST_LABEL).then_some(label)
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

pub fn put_labels(page: Id, found: &[String]) -> Result<()> {
    let clean: std::collections::BTreeSet<String> =
        found.iter().filter_map(|one| clean_label(one)).collect();
    let clean = clean.into_iter().take(MOST_LABELS);
    PageLabel::insert_all(clean.map(|label| NewPageLabel { page, label }))?;
    Ok(())
}

pub fn add_labels(page: Id, more: &[String]) -> Result<()> {
    if more.is_empty() {
        return Ok(());
    }
    let mut all = labels_of(page)?;
    all.extend_from_slice(more);
    statement("DELETE FROM page_label WHERE page = $1")
        .bind(page)
        .execute()?;
    put_labels(page, &all)
}

pub fn labels_of(page: Id) -> Result<Vec<String>> {
    let rows: Vec<(String,)> =
        statement("SELECT label FROM page_label WHERE page = $1 ORDER BY label LIMIT 20")
            .bind(page)
            .rows()?;
    Ok(rows.into_iter().map(|(label,)| label).collect())
}

pub fn known_labels(access: &Access, space: Option<Id>) -> Result<Vec<String>> {
    let rows: Vec<(String, i64)> = access
        .ask(crate::visible!(
            "SELECT l.label, count(*) FROM page_label l JOIN wiki_page p ON p.id = l.page
             WHERE p.state = 'current' AND ",
            crate::may_see!(),
            " GROUP BY l.label ORDER BY count(*) FILTER (WHERE p.space = $5) > 0 DESC, count(*) DESC, l.label LIMIT 200"
        ))
        .bind(space)
        .rows()?;
    Ok(rows.into_iter().map(|(label, _)| label).collect())
}

pub fn reactions(given: &[(String, i64, bool)]) -> Vec<ReactionRow> {
    let shown = REACTIONS.iter().map(|emoji| {
        let found = given.iter().find(|(name, _, _)| name == emoji);
        ReactionRow {
            emoji: (*emoji).to_owned(),
            count: found.map_or(0, |(_, count, _)| *count),
            mine: found.is_some_and(|(_, _, mine)| *mine),
        }
    });
    shown.collect()
}

fn check_reaction(emoji: &str) -> Result<()> {
    if REACTIONS.contains(&emoji) {
        return Ok(());
    }
    Err(refuse(
        "Pick one of the reactions",
        "Wähle eine der Reaktionen",
    ))
}

pub fn react_to_comment(access: &Access, comment: Id, emoji: &str, on: bool) -> Result<()> {
    let page = access
        .page(Comment::get(comment)?.page, Role::View)?
        .page
        .id;
    check_reaction(emoji)?;
    let text = if on {
        "INSERT INTO comment_reaction (comment, person, emoji) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM comment_reaction WHERE comment = $1 AND person = $2 AND emoji = $3"
    };
    statement(text)
        .bind(comment)
        .bind(access.me().to_owned())
        .bind(emoji.to_owned())
        .execute()?;
    crate::live::text_changed(page)
}

pub fn on_comments(page: Id, me: &str) -> Result<BTreeMap<i64, Vec<ReactionRow>>> {
    let rows: Vec<(Id, String, i64, bool)> = statement(
        "SELECT r.comment, r.emoji, count(*), bool_or(r.person = $2)
         FROM comment_reaction r JOIN comment c ON c.id = r.comment
         WHERE c.page = $1 GROUP BY r.comment, r.emoji ORDER BY min(r.id) LIMIT 5000",
    )
    .bind(page)
    .bind(me.to_owned())
    .rows()?;
    let mut all: BTreeMap<i64, Vec<ReactionRow>> = BTreeMap::new();
    for (comment, emoji, count, mine) in rows {
        let given = ReactionRow { emoji, count, mine };
        all.entry(comment.get()).or_default().push(given);
    }
    Ok(all)
}

pub fn react(access: &Access, page: Id, emoji: &str, on: bool) -> Result<()> {
    access.page(page, Role::View)?;
    check_reaction(emoji)?;
    let text = if on {
        "INSERT INTO reaction (page, person, emoji, created_at) VALUES ($1, $2, $3, now()) ON CONFLICT DO NOTHING"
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
    mark_for(access.me(), page, mark, on)
}

pub fn mark_for(person: &str, page: Id, mark: Mark, on: bool) -> Result<()> {
    if !on {
        statement("DELETE FROM page_mark WHERE page = $1 AND person = $2 AND kind = $3")
            .bind(page)
            .bind(person.to_owned())
            .bind(mark.name())
            .execute()?;
        return Ok(());
    }
    statement(
        "INSERT INTO page_mark (page, person, kind, created_at) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING",
    )
    .bind(page)
    .bind(person.to_owned())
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

pub fn record_visit(page: Id, me: &str) -> Result<()> {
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
    Ok(())
}

pub fn forget_person(person: &str) -> Result<()> {
    let person = person.to_owned();
    for text in [
        "DELETE FROM draft WHERE person = $1",
        "WITH held AS (SELECT id FROM draft WHERE writers ? $1 ORDER BY id FOR UPDATE)
         UPDATE draft d SET writers = d.writers - $1 FROM held WHERE d.id = held.id",
        "DELETE FROM presence WHERE person = $1",
        "DELETE FROM visit WHERE person = $1",
        "DELETE FROM page_mark WHERE person = $1",
        "DELETE FROM space_mark WHERE person = $1",
        "DELETE FROM reaction WHERE person = $1",
        "DELETE FROM comment_reaction WHERE person = $1",
        "DELETE FROM access_request WHERE person = $1",
        "DELETE FROM version_author WHERE person = $1",
        "DELETE FROM daily WHERE person = $1",
        "DELETE FROM follow WHERE person = $1",
        "DELETE FROM follow WHERE other = $1",
        "UPDATE task SET person = NULL WHERE person = $1",
    ] {
        statement(text).bind(person.clone()).execute()?;
    }
    Ok(())
}
