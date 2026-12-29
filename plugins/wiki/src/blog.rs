use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::Access;
use crate::language::refuse;
use crate::names::Names;
use crate::part::{Part, Turn};
use crate::tables::WikiPage;

const AT_ONCE: i64 = 20;
const MOST_DRAFTS: i64 = 50;
const A_DAY: Duration = Duration::from_secs(86_400);

#[data]
pub struct Post {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub excerpt: String,
    pub author: String,
    pub posted_at: Option<Timestamp>,
    pub comments: i64,
    pub is_new: bool,
}

type Row = (
    Id,
    String,
    String,
    String,
    String,
    Option<Timestamp>,
    i64,
    bool,
    i64,
);

fn shown(rows: Vec<Row>) -> Result<Vec<Post>> {
    let names = Names::of(rows.iter().map(|row| &row.4))?;
    let posts = rows.into_iter().map(|row| Post {
        id: row.0,
        title: row.1,
        emoji: row.2,
        excerpt: row.3,
        author: names.name(&row.4),
        posted_at: row.5,
        comments: row.6,
        is_new: row.7,
    });
    Ok(posts.collect())
}

pub fn list(access: &Access, space: Id, page: &str) -> Result<(Vec<Post>, Option<Part>)> {
    let (rows, turn) = Turn::to(page, AT_ONCE).read(|turn| posted(access, space, turn))?;
    let part = turn.part(rows.len(), rows.first().map_or(0, |row| row.8));
    Ok((shown(rows)?, part))
}

fn posted(access: &Access, space: Id, turn: Turn) -> Result<Vec<Row>> {
    access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, p.excerpt, p.owner, p.posted_at,
                    (SELECT count(*) FROM comment c WHERE c.page = p.id AND c.deleted_at IS NULL),
                    p.owner <> $1 AND NOT EXISTS (SELECT 1 FROM visit v WHERE v.page = p.id AND v.person = $1),
                    count(*) OVER ()
             FROM wiki_page p
             WHERE p.space = $5 AND p.is_post AND p.state = 'current' AND p.published IS NOT NULL AND ",
            crate::may_see!(),
            " ORDER BY p.posted_at DESC, p.id DESC LIMIT $6 OFFSET $7"
        ))
        .bind(space)
        .bind(turn.size)
        .bind(turn.skip())
        .rows()
}

pub fn drafts(access: &Access, space: Id) -> Result<Vec<Post>> {
    let rows: Vec<Row> = statement(
        "SELECT p.id, coalesce(d.title, p.title), p.emoji, '', p.owner, NULL::timestamptz, 0::bigint, FALSE, 0::bigint
         FROM wiki_page p LEFT JOIN draft d ON d.page = p.id AND d.person = p.owner
         WHERE p.space = $1 AND p.is_post AND p.owner = $2 AND p.state = 'current' AND p.published IS NULL
         ORDER BY p.id DESC LIMIT $3",
    )
    .bind(space)
    .bind(access.me().to_owned())
    .bind(MOST_DRAFTS)
    .rows()?;
    shown(rows)
}

pub fn make(page: &WikiPage, at: Option<Timestamp>) -> Result<bool> {
    if page.parent.is_some() {
        return Ok(false);
    }
    statement("UPDATE wiki_page SET is_post = TRUE, posted_at = $2 WHERE id = $1")
        .bind(page.id)
        .bind(at)
        .execute()?;
    Ok(true)
}

pub fn set_day(access: &Access, id: Id, at: Timestamp) -> Result<()> {
    let page = access.editable(id)?.page;
    if page.posted_at.is_none() {
        return Err(Error::not_found());
    }
    let now = Timestamp::now();
    if at.minus(A_DAY) > now {
        return Err(refuse(
            "Choose a day that is not in the future",
            "Wähle einen Tag, der nicht in der Zukunft liegt",
        ));
    }
    statement("UPDATE wiki_page SET posted_at = $2 WHERE id = $1")
        .bind(page.id)
        .bind(at.min(now))
        .execute()?;
    crate::live::text_changed(id)
}
