use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::from_str;

use crate::social::Given;
use crate::status::Status;

pub struct Standing {
    pub starred: bool,
    pub watching: bool,
    pub following: Option<bool>,
    pub restricted: bool,
    pub draft: bool,
    pub news_since: Option<i32>,
    pub labels: Vec<String>,
    pub reactions: Vec<Given>,
    pub status: Option<Status>,
}

type Row = (
    bool,
    bool,
    Option<bool>,
    bool,
    bool,
    Option<i32>,
    Option<bool>,
    String,
    String,
    Option<String>,
);

pub fn of(page: Id, me: &str) -> Result<Standing> {
    let row: Row = statement(
        "SELECT EXISTS (SELECT 1 FROM page_mark WHERE page = $1 AND person = $2 AND kind = 'star'),
                EXISTS (SELECT 1 FROM page_mark WHERE page = $1 AND person = $2 AND kind = 'watch'),
                (SELECT EXISTS (SELECT 1 FROM follow f WHERE f.person = $2 AND f.other = p.owner)
                 FROM wiki_page p WHERE p.id = $1 AND p.owner <> $2),
                EXISTS (SELECT 1 FROM guard WHERE page = $1),
                EXISTS (SELECT 1 FROM draft WHERE page = $1 AND person IN ($2, '') AND discarded_at IS NULL),
                news.seen, news.fresh,
                (SELECT coalesce(jsonb_agg(label ORDER BY lower(label) COLLATE \"C\"), '[]')::text FROM page_label WHERE page = $1),
                (SELECT coalesce(jsonb_agg(jsonb_build_array(emoji, count, mine, people) ORDER BY first), '[]')::text FROM (
                    SELECT emoji, count(*) AS count, bool_or(person = $2) AS mine, min(id) AS first,
                           jsonb_agg(person ORDER BY id) FILTER (WHERE turn <= 10) AS people
                    FROM (SELECT id, emoji, person, row_number() OVER (PARTITION BY emoji ORDER BY id) AS turn
                          FROM reaction WHERE page = $1) one GROUP BY emoji) given),
                (SELECT jsonb_build_object('text', text, 'colour', colour)::text FROM page_status WHERE page = $1)
         FROM (SELECT max(v.number) FILTER (WHERE v.created_at <= s.visited_at) AS seen,
                      bool_or(v.created_at > s.visited_at AND (v.author <> $2 OR EXISTS (SELECT 1 FROM version_author w WHERE w.version = v.id AND w.person <> $2))) AS fresh
               FROM page_version v JOIN visit s ON s.page = v.page AND s.person = $2
               WHERE v.page = $1) news",
    )
    .bind(page)
    .bind(me.to_owned())
    .one()?
    .ok_or_else(Error::not_found)?;
    let (starred, watching, following, restricted, draft, seen, fresh, labels, given, status) = row;
    Ok(Standing {
        starred,
        watching,
        following,
        restricted,
        draft,
        news_since: seen.filter(|_| fresh == Some(true)),
        status: status.as_deref().map(from_str).transpose()?,
        labels: from_str(&labels)?,
        reactions: from_str(&given)?,
    })
}
