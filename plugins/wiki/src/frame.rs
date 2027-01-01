use acloud::pages::wants;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::shortcuts::{self, ShortcutView};
use crate::tables::{Space, WikiPage};
use crate::tree::{Node, ancestors, open_tree};
use crate::wanted::{wants_tree, when};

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
    pub post: bool,
    pub tree: Vec<Node>,
    pub crumbs: Vec<Crumb>,
    pub shortcuts: Vec<ShortcutView>,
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
        starred: row.9,
        watching: row.10,
        pages: row.11,
    })
}

macro_rules! space_row {
    ($description:literal) => {
        concat!("SELECT s.id, s.key, s.name, ", $description, ", s.emoji, s.colour, s.kind, s.archived_at IS NOT NULL,
                s.home_page,
                EXISTS (SELECT 1 FROM space_mark m WHERE m.space = s.id AND m.person = $1 AND m.kind = 'star') AS starred,
                EXISTS (SELECT 1 FROM space_mark m WHERE m.space = s.id AND m.person = $1 AND m.kind = 'watch'),
                0::bigint
         FROM space s ")
    };
}

fn one(access: &Access, id: Id) -> Result<SpaceView> {
    let row: Option<Row> =
        acloud::db::statement(concat!(space_row!("s.description"), "WHERE s.id = $2"))
            .bind(access.me().to_owned())
            .bind(id)
            .one()?;
    row.and_then(|row| view(access, row))
        .ok_or_else(Error::not_found)
}

pub fn spaces(access: &Access, query: &str, archived: bool) -> Result<Vec<SpaceView>> {
    let rows: Vec<Row> = acloud::db::statement(concat!(
        space_row!("left(s.description, 200)"),
        "
         WHERE s.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($2::jsonb)))
           AND (s.archived_at IS NOT NULL) = $3
           AND (strpos(lower(s.name), $4) > 0 OR strpos(lower(s.key), $4) > 0 OR strpos(lower(s.description), $4) > 0)
         ORDER BY starred DESC, (s.kind = 'personal') DESC, lower(s.name) COLLATE \"C\", s.id LIMIT $5"
    ))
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

fn path_of(space: &SpaceView) -> String {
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
            spaces: when("frame", || spaces(access, "", false))?,
            space: None,
            page: None,
            post: false,
            tree: Vec::new(),
            crumbs: Vec::new(),
            shortcuts: Vec::new(),
        })
    }

    pub fn in_space(access: &Access, space: &Space) -> Result<Self> {
        let mut frame = Self::plain(access)?;
        if !wants("frame") {
            return Ok(frame);
        }
        frame.enter(access, space.id)?;
        frame.shortcuts = shortcuts::list(access, space.id)?;
        frame.tree = open_tree(
            access,
            space.id,
            &space
                .home_page
                .into_iter()
                .map(Id::from)
                .collect::<Vec<_>>(),
        )?;
        Ok(frame)
    }

    pub fn on_page(access: &Access, page: &WikiPage) -> Result<Self> {
        let mut frame = Self::plain(access)?;
        match frame.spaces.iter().find(|space| space.id == page.space) {
            Some(space) => frame.show(space.clone()),
            None => frame.enter(access, page.space)?,
        }
        if !wants_tree() {
            return Ok(frame);
        }
        frame.shortcuts = shortcuts::list(access, page.space)?;
        frame.page = Some(page.id);
        frame.post = page.is_post;
        let above = ancestors(access, page.id)?;
        frame.crumbs.extend(above.iter().map(|node| Crumb {
            label: title_of(node),
            path: format!("/pages/{}", node.id),
        }));
        if page.state == "current" {
            let mut open: Vec<Id> = above.iter().map(|node| node.id).collect();
            open.push(page.id);
            open.extend(frame.space.as_ref().and_then(|space| space.home));
            frame.tree = open_tree(access, page.space, &open)?;
        }
        Ok(frame)
    }

    fn enter(&mut self, access: &Access, id: Id) -> Result<()> {
        self.show(one(access, id)?);
        Ok(())
    }

    fn show(&mut self, space: SpaceView) {
        self.crumbs.push(Crumb {
            label: space.name.clone(),
            path: path_of(&space),
        });
        self.space = Some(space);
    }
}
