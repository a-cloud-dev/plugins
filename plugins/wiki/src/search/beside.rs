use acloud::prelude::*;

use super::wording::Wording;
use super::{Filter, Hit, Part, authors, from_a_word, on_pages, since};
use crate::access::Access;
use crate::names::Names;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Beside {
    Comment,
    File,
    InFile,
}

type Row = (
    Id,
    Id,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Timestamp,
    Option<String>,
);

const COMMENTS: &str = crate::visible_with!(
    below!(),
    ", ",
    terms!("$10"),
    ", hit AS MATERIALIZED (
         SELECT asked.* FROM (
             SELECT o.id, p.id AS page, p.title, p.emoji, s.name AS space, o.said, o.author, o.origin, o.created_at
             FROM comment o JOIN wiki_page p ON p.id = o.page JOIN space s ON s.id = p.space
             WHERE (($10::jsonb ->> 'clauses')::int = 0 OR o.words LIKE ANY(ARRAY(SELECT '% ' || term.value || '%' FROM term WHERE term.clause = 0)))
               AND (SELECT count(DISTINCT term.clause) FROM term WHERE strpos(o.words, ' ' || term.value) > 0) = ($10::jsonb ->> 'clauses')::int
               AND o.said IS NOT NULL AND o.deleted_at IS NULL
               AND ($8::jsonb IS NULL OR (o.origin IS NULL AND o.author = ANY(ARRAY(SELECT jsonb_array_elements_text($8::jsonb)))))
               AND ($9::timestamptz IS NULL OR o.created_at >= $9) AND ",
    on_page!(),
    crate::may_see!(),
    " ORDER BY o.created_at DESC, o.id DESC
             LIMIT CASE WHEN ($10::jsonb ->> 'strict')::bool THEN NULL ELSE $11::bigint + $12::bigint END) asked
         WHERE ",
    holds!("$10", "asked.said"),
    " ORDER BY created_at DESC, id DESC LIMIT $11 OFFSET $12)
     SELECT h.id, h.page, h.title, h.emoji, h.space, ",
    excerpt!("h.said"),
    ", h.author, h.origin, h.created_at, NULL::text FROM hit h",
    look!("$10", "h.said"),
    "ORDER BY h.created_at DESC, h.id DESC"
);

const FILES: &str = crate::visible_with!(
    below!(),
    ", ",
    terms!("$10"),
    ", matched AS MATERIALIZED (
          SELECT one.id, bool_or(one.inside) AS inside FROM (
              SELECT a.id, term.clause, FALSE AS inside FROM term JOIN attachment a ON a.newest IS NULL AND a.deleted_at IS NULL AND strpos(lower(a.name), term.value) > 0
              UNION ALL
              SELECT a.id, w.clause, TRUE FROM (
                  SELECT f.blob, term.clause FROM term CROSS JOIN LATERAL (
                      SELECT blob FROM file_words
                      WHERE letter = term.first AND strpos(words, ' ' || term.value) > 0 OFFSET 0) f) w
              JOIN attachment a ON a.newest IS NULL AND a.deleted_at IS NULL AND a.blob = w.blob) one
          GROUP BY one.id HAVING count(DISTINCT one.clause) = ($10::jsonb ->> 'clauses')::int),
      hit AS MATERIALIZED (
          SELECT asked.* FROM (
          SELECT o.id, p.id AS page, p.title, p.emoji, s.name AS space, o.name, o.blob, o.owner, o.created_at
          FROM attachment o JOIN wiki_page p ON p.id = o.page JOIN space s ON s.id = p.space
          WHERE (($10::jsonb ->> 'clauses')::int = 0 OR o.id IN (SELECT id FROM matched WHERE inside OR NOT $13))
            AND ($8::jsonb IS NULL OR o.owner = ANY(ARRAY(SELECT jsonb_array_elements_text($8::jsonb))))
            AND ($9::timestamptz IS NULL OR o.created_at >= $9) AND ",
    on_page!(),
    crate::may_see!(),
    " ORDER BY o.created_at DESC, o.id DESC
              LIMIT CASE WHEN ($10::jsonb ->> 'strict')::bool THEN NULL ELSE $11::bigint + $12::bigint END) asked
          WHERE ",
    holds!("$10", "asked.name || '\n' || coalesce((SELECT t.body FROM file_text t WHERE t.blob = asked.blob), '')"),
    " ORDER BY created_at DESC, id DESC LIMIT $11 OFFSET $12)
      SELECT h.id, h.page, h.title, h.emoji, h.space,
          CASE WHEN look.at IS NULL THEN '' ELSE ",
    excerpt!("t.body"),
    " END,
          h.owner, NULL::text, h.created_at, h.name
      FROM hit h LEFT JOIN file_text t ON t.blob = h.blob",
    look!("$10", "t.body"),
    "ORDER BY h.created_at DESC, h.id DESC"
);

pub fn asked(kind: &str) -> Option<Beside> {
    match kind {
        "comment" => Some(Beside::Comment),
        "file" => Some(Beside::File),
        _ => None,
    }
}

pub fn find(
    access: &Access,
    filter: &Filter,
    words: &Wording,
    (what, part): (Beside, Part),
) -> Result<Vec<Hit>> {
    let query = access.ask(match what {
        Beside::Comment => COMMENTS,
        Beside::File | Beside::InFile => FILES,
    });
    let query = on_pages(query, filter)
        .bind(authors(access, filter).map(Json))
        .bind(since(&filter.days))
        .bind(Json(words.told()))
        .bind(part.most)
        .bind(part.from);
    let rows: Vec<Row> = match what {
        Beside::Comment => query.rows()?,
        _ => query.bind(what == Beside::InFile).rows()?,
    };
    let names = Names::of(rows.iter().filter_map(|row| row.6.as_ref()))?;
    let shown = rows.into_iter().map(|row| {
        let by = row.6.map(|person| names.name(&person));
        Hit {
            id: row.1,
            title: row.2,
            emoji: row.3,
            space: row.4,
            comment: row.9.is_none().then_some(row.0),
            file: row.9,
            excerpt: from_a_word(row.5),
            editor: row.7.or(by),
            edited_at: Some(row.8),
        }
    });
    Ok(shown.collect())
}
