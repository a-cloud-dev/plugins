use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::to_string;

use crate::access::{Access, Role};

const MOST_CHILDREN: i64 = 1000;
const MOST_OPEN: i64 = 200;
const MOST_ROWS: i64 = 3000;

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

#[data]
#[derive(Clone, Debug)]
pub struct TreeRow {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub depth: i32,
    pub open: bool,
    pub children: bool,
    pub published: bool,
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
                    EXISTS (SELECT 1 FROM wiki_page c WHERE c.space = p.space AND c.parent = p.id AND c.state = 'current')
             FROM wiki_page p
             WHERE p.space = $5 AND (p.parent = $6 OR ($6::bigint IS NULL AND p.parent IS NULL)) AND p.state = 'current' AND ",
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

fn opened(access: &Access, space: Id) -> Result<BTreeSet<Id>> {
    let rows: Vec<(Id,)> = statement(
        "SELECT m.page FROM page_mark m JOIN wiki_page p ON p.id = m.page
         WHERE m.person = $1 AND m.kind = 'open' AND p.space = $2 AND p.state = 'current'
         ORDER BY m.created_at DESC LIMIT $3",
    )
    .bind(access.me().to_owned())
    .bind(space)
    .bind(MOST_OPEN)
    .rows()?;
    Ok(rows.into_iter().map(|(page,)| page).collect())
}

pub fn set_open(access: &Access, page: Id, open: bool) -> Result<()> {
    let text = if open {
        "INSERT INTO page_mark (page, person, kind, created_at) VALUES ($1, $2, 'open', $3)
         ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM page_mark WHERE page = $1 AND person = $2 AND kind = 'open' AND $3::timestamptz IS NOT NULL"
    };
    statement(text)
        .bind(page)
        .bind(access.me().to_owned())
        .bind(Timestamp::now())
        .execute()?;
    Ok(())
}

fn levels(
    access: &Access,
    space: Id,
    open: &BTreeSet<Id>,
) -> Result<BTreeMap<Option<Id>, Vec<Node>>> {
    access.require_space(space, Role::View)?;
    let rows: Vec<Row> = access
        .ask(crate::visible!(
            "SELECT p.id, p.parent, p.title, p.emoji, p.published IS NOT NULL,
                    EXISTS (SELECT 1 FROM wiki_page c WHERE c.space = p.space AND c.parent = p.id AND c.state = 'current')
             FROM wiki_page p
             WHERE p.space = $5 AND p.state = 'current'
               AND (p.parent IS NULL OR p.parent IN (SELECT value::bigint FROM jsonb_array_elements_text($6::jsonb))) AND ",
            crate::may_see!(),
            " ORDER BY p.parent IS NOT NULL, p.position, p.id LIMIT $7"
        ))
        .bind(space)
        .bind(to_string(open)?)
        .bind(MOST_ROWS)
        .rows()?;
    let mut levels: BTreeMap<Option<Id>, Vec<Node>> = BTreeMap::new();
    for found in rows.into_iter().map(node) {
        levels.entry(found.parent).or_default().push(found);
    }
    Ok(levels)
}

pub fn open_tree(access: &Access, space: Id, path: &[Id]) -> Result<Vec<TreeRow>> {
    let mut open = opened(access, space)?;
    open.extend(path);
    let mut levels = levels(access, space, &open)?;
    let mut rows = Vec::new();
    let roots = levels.remove(&None).unwrap_or_default();
    let mut waiting: Vec<(Node, i32)> = roots.into_iter().rev().map(|node| (node, 0)).collect();
    while let Some((node, depth)) = waiting.pop() {
        let below = levels.remove(&Some(node.id));
        rows.push(TreeRow {
            id: node.id,
            title: node.title,
            emoji: node.emoji,
            depth,
            open: below.is_some(),
            children: node.children,
            published: node.published,
        });
        let below = below.into_iter().flatten().rev();
        waiting.extend(below.map(|child| (child, depth + 1)));
    }
    Ok(rows)
}
