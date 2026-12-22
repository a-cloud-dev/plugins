use std::collections::BTreeMap;

use acloud::prelude::*;

use crate::access::{Access, Role};

const MOST_CHILDREN: i64 = 1000;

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
             WHERE p.space = $5 AND p.parent IS NOT DISTINCT FROM $6 AND p.state = 'current' AND ",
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

pub fn open_tree(access: &Access, space: Id, open: &[Id]) -> Result<Vec<TreeRow>> {
    let mut levels: BTreeMap<Id, Vec<Node>> = BTreeMap::new();
    let roots = children(access, space, None)?;
    for parent in open {
        levels.insert(*parent, children(access, space, Some(*parent))?);
    }
    let mut rows = Vec::new();
    let mut waiting: Vec<(Node, i32)> = roots.into_iter().rev().map(|node| (node, 0)).collect();
    while let Some((node, depth)) = waiting.pop() {
        let below = levels.remove(&node.id);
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
