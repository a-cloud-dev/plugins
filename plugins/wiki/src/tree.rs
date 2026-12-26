use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::to_string;

use crate::access::{Access, Role};

const MOST_CHILDREN: i64 = 1000;
pub const MOST_ROWS: usize = 2000;

#[data]
#[derive(Clone, Debug)]
pub struct Node {
    pub id: Id,
    pub parent: Option<Id>,
    pub title: String,
    pub emoji: String,
    pub published: bool,
    pub children: bool,
}

type Row = (Id, Option<Id>, String, String, bool, bool);

fn node((id, parent, title, emoji, published, children): Row) -> Node {
    Node {
        id,
        parent,
        title,
        emoji,
        published,
        children,
    }
}

pub fn children(access: &Access, space: Id, parent: Option<Id>) -> Result<Vec<Node>> {
    access.require_space(space, Role::View)?;
    let rows: Vec<Row> = access
        .ask(crate::visible!(
            "SELECT p.id, p.parent, p.title, p.emoji, p.published IS NOT NULL,
                    EXISTS (SELECT 1 FROM wiki_page c WHERE c.space = p.space AND c.parent = p.id AND c.state = 'current' AND ",
            crate::sees!("c"),
            ")
             FROM wiki_page p
             WHERE p.space = $5 AND (p.parent = $6 OR ($6::bigint IS NULL AND p.parent IS NULL AND NOT p.is_post)) AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY p.position, p.id LIMIT $7"
        ))
        .bind(space)
        .bind(parent)
        .bind(MOST_CHILDREN)
        .rows()?;
    Ok(rows.into_iter().map(node).collect())
}

pub fn ancestors(access: &Access, page: Id) -> Result<Vec<Node>> {
    let rows: Vec<Row> = access
        .ask(crate::visible_with!(
            "up AS (
                 SELECT id, parent, 0 AS depth FROM wiki_page WHERE id = $5
                 UNION ALL SELECT n.id, n.parent, up.depth + 1 FROM wiki_page n JOIN up ON n.id = up.parent)
             SELECT p.id, p.parent, p.title, p.emoji, p.published IS NOT NULL, TRUE
             FROM wiki_page p JOIN up ON up.id = p.id WHERE up.depth > 0 AND ",
            crate::may_see!(),
            " ORDER BY up.depth DESC"
        ))
        .bind(page)
        .rows()?;
    Ok(rows.into_iter().map(node).collect())
}

pub fn open(access: &Access, page: Id) -> Result<Vec<Node>> {
    let found = access.page(page, Role::View)?.page;
    statement(
        "INSERT INTO page_mark (page, person, kind, created_at) VALUES ($1, $2, 'open', $3)
         ON CONFLICT DO NOTHING",
    )
    .bind(page)
    .bind(access.me().to_owned())
    .bind(Timestamp::now())
    .execute()?;
    children(access, found.space, Some(page))
}

fn levels(access: &Access, space: Id, path: &[Id]) -> Result<BTreeMap<Option<Id>, Vec<Node>>> {
    access.require_space(space, Role::View)?;
    let rows: Vec<Row> = access
        .ask(crate::visible_with!(
            "way AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($6::jsonb)),
             opened AS MATERIALIZED (
                 SELECT id FROM way UNION
                 SELECT m.page FROM page_mark m JOIN wiki_page o ON o.id = m.page
                 WHERE m.person = $1 AND m.kind = 'open' AND o.space = $5),
             reached AS (
                 SELECT o.id, 0 AS depth FROM opened JOIN wiki_page o ON o.id = opened.id
                 WHERE o.space = $5 AND o.parent IS NULL AND NOT o.is_post AND o.state = 'current'
                 UNION ALL
                 SELECT o.id, reached.depth + 1 FROM reached JOIN wiki_page o ON o.parent = reached.id
                 JOIN opened ON opened.id = o.id WHERE o.space = $5 AND o.state = 'current'),
             shown AS (
                 SELECT id, 0 AS depth FROM wiki_page WHERE space = $5 AND parent IS NULL AND NOT is_post AND state = 'current'
                 UNION ALL
                 SELECT c.id, reached.depth + 1 FROM reached JOIN wiki_page c ON c.parent = reached.id
                 WHERE c.space = $5 AND c.state = 'current')
             SELECT p.id, p.parent, p.title, p.emoji, p.published IS NOT NULL,
                    (SELECT TRUE FROM wiki_page c WHERE c.space = $5 AND c.parent = p.id AND c.state = 'current' AND ",
            crate::sees!("c"),
            " LIMIT 1) IS NOT NULL
             FROM shown JOIN wiki_page p ON p.id = shown.id WHERE ",
            crate::may_see!(),
            " ORDER BY p.parent IS NOT NULL, p.parent NOT IN (SELECT id FROM way), shown.depth, p.position, p.id LIMIT $7"
        ))
        .bind(space)
        .bind(to_string(path)?)
        .bind(MOST_ROWS as i64)
        .rows()?;
    let mut levels: BTreeMap<Option<Id>, Vec<Node>> = BTreeMap::new();
    for found in rows.into_iter().map(node) {
        levels.entry(found.parent).or_default().push(found);
    }
    Ok(levels)
}

pub fn open_tree(access: &Access, space: Id, path: &[Id]) -> Result<Vec<Node>> {
    let mut levels = levels(access, space, path)?;
    let mut waiting = levels.remove(&None).unwrap_or_default();
    waiting.reverse();
    let mut nodes = Vec::new();
    while let Some(node) = waiting.pop() {
        let below = levels.remove(&Some(node.id));
        waiting.extend(below.into_iter().flatten().rev());
        nodes.push(node);
    }
    Ok(nodes)
}

pub fn below(access: &Access, tree: &[Node], space: Id, page: Id) -> Result<Vec<Node>> {
    if tree.len() >= MOST_ROWS {
        return children(access, space, Some(page));
    }
    let found = tree.iter().filter(|node| node.parent == Some(page));
    Ok(found.cloned().collect())
}
