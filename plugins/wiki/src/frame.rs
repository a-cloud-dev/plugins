use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::tables::{Space, WikiPage};
use crate::tree::{Node, TreeRow, ancestors, open_tree};

const MOST_SPACES: i64 = 300;

#[data]
#[derive(Clone)]
pub struct SpaceView {
    pub id: Id,
    pub key: String,
    pub name: String,
    pub description: String,
    pub emoji: String,
    pub colour: String,
    pub personal: bool,
    pub archived: bool,
    pub home: Option<Id>,
    pub default_role: Option<Role>,
    pub role: Role,
    pub starred: bool,
    pub watching: bool,
    pub pages: i64,
}

#[data]
pub struct Crumb {
    pub label: String,
    pub path: String,
}

#[data]
pub struct Frame {
    pub spaces: Vec<SpaceView>,
    pub space: Option<SpaceView>,
    pub page: Option<Id>,
    pub tree: Vec<TreeRow>,
    pub crumbs: Vec<Crumb>,
}

type Row = (
    Id,
    String,
    String,
    String,
    String,
    String,
    String,
    bool,
    Option<i64>,
    Option<i32>,
    bool,
    bool,
    i64,
);

fn view(access: &Access, row: Row) -> Option<SpaceView> {
    Some(SpaceView {
        id: row.0,
        role: access.role_in(row.0)?,
        key: row.1,
        name: row.2,
        description: row.3,
        emoji: row.4,
        colour: row.5,
        personal: row.6 == "personal",
        archived: row.7,
        home: row.8.map(Id::from),
        default_role: row.9.and_then(Role::from_rank),
        starred: row.10,
        watching: row.11,
        pages: row.12,
    })
}

pub fn spaces(access: &Access, query: &str, archived: bool) -> Result<Vec<SpaceView>> {
    let rows: Vec<Row> = acloud::db::statement(
        "SELECT s.id, s.key, s.name, s.description, s.emoji, s.colour, s.kind, s.archived_at IS NOT NULL,
                s.home_page, s.default_role,
                EXISTS (SELECT 1 FROM space_mark m WHERE m.space = s.id AND m.person = $1 AND m.kind = 'star') AS starred,
                EXISTS (SELECT 1 FROM space_mark m WHERE m.space = s.id AND m.person = $1 AND m.kind = 'watch'),
                0::bigint
         FROM space s
         WHERE s.id IN (SELECT value::bigint FROM jsonb_array_elements_text($2::jsonb))
           AND (s.archived_at IS NOT NULL) = $3
           AND (strpos(lower(s.name), $4) > 0 OR strpos(lower(s.key), $4) > 0 OR strpos(lower(s.description), $4) > 0)
         ORDER BY starred DESC, (s.kind = 'personal') DESC, lower(s.name), s.id LIMIT $5",
    )
    .bind(access.me().to_owned())
    .bind(access.space_ids().to_owned())
    .bind(archived)
    .bind(query.trim().to_lowercase())
    .bind(MOST_SPACES)
    .rows()?;
    Ok(rows
        .into_iter()
        .filter_map(|row| view(access, row))
        .collect())
}

pub fn by_key(access: &Access, key: &str) -> Result<Space> {
    let space = Space::query()
        .filter(Space::KEY.eq(key))
        .first()?
        .ok_or_else(Error::not_found)?;
    access.require_space(space.id, Role::View)?;
    Ok(space)
}

pub fn path_of(space: &SpaceView) -> String {
    match space.home {
        Some(home) => format!("/pages/{home}"),
        None => format!("/spaces/{}/pages", space.key),
    }
}

pub fn title_of(node: &Node) -> String {
    if node.title.is_empty() {
        return "…".to_owned();
    }
    node.title.clone()
}

impl Frame {
    pub fn plain(access: &Access) -> Result<Self> {
        Ok(Self {
            spaces: spaces(access, "", false)?,
            space: None,
            page: None,
            tree: Vec::new(),
            crumbs: Vec::new(),
        })
    }

    pub fn in_space(access: &Access, space: &Space) -> Result<Self> {
        let mut frame = Self::plain(access)?;
        frame.enter(access, space.id, space.archived_at.is_some())?;
        frame.tree = open_tree(access, space.id, &[])?;
        Ok(frame)
    }

    pub fn on_page(access: &Access, page: &WikiPage, fold: bool) -> Result<Self> {
        let mut frame = Self::plain(access)?;
        if frame.enter(access, page.space, false).is_err() {
            frame.enter(access, page.space, true)?;
        }
        frame.page = Some(page.id);
        let above = ancestors(access, page.id)?;
        frame.crumbs.extend(above.iter().map(|node| Crumb {
            label: title_of(node),
            path: format!("/pages/{}", node.id),
        }));
        if page.state == "current" {
            let mut open: Vec<Id> = above.iter().map(|node| node.id).collect();
            if !fold {
                open.push(page.id);
            }
            frame.tree = open_tree(access, page.space, &open)?;
        }
        Ok(frame)
    }

    fn enter(&mut self, access: &Access, id: Id, archived: bool) -> Result<()> {
        let held = self.spaces.iter().find(|space| space.id == id).cloned();
        let space = match held {
            Some(space) => Some(space),
            None => spaces(access, "", archived)?
                .into_iter()
                .find(|space| space.id == id),
        };
        let space = space.ok_or_else(Error::not_found)?;
        self.crumbs.push(Crumb {
            label: space.name.clone(),
            path: path_of(&space),
        });
        self.space = Some(space);
        Ok(())
    }
}
