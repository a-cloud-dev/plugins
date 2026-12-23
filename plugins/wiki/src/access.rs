use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::to_string;
use acloud::sharing::{Held, accessible};

use crate::language::{is_german, refuse, speaking};
use crate::tables::{Restriction, Space, WikiPage};

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    View = 1,
    Comment = 2,
    Edit = 3,
    Admin = 4,
}

impl Role {
    pub fn rank(self) -> i32 {
        self as i32
    }

    pub fn from_rank(rank: i32) -> Option<Self> {
        match rank {
            1 => Some(Self::View),
            2 => Some(Self::Comment),
            3 => Some(Self::Edit),
            4 => Some(Self::Admin),
            _ => None,
        }
    }

    pub fn actions(self) -> &'static [&'static str] {
        match self {
            Self::View => &["view"],
            Self::Comment => &["view", "comment"],
            Self::Edit => &["view", "comment", "edit"],
            Self::Admin => &["view", "comment", "edit", "delete", "share"],
        }
    }

    pub fn of(actions: &[String]) -> Option<Self> {
        let has = |name: &str| actions.iter().any(|action| action == name);
        [
            (Self::Admin, "share"),
            (Self::Edit, "edit"),
            (Self::Comment, "comment"),
            (Self::View, "view"),
        ]
        .into_iter()
        .find(|(_, action)| has(action))
        .map(|(role, _)| role)
    }
}

#[macro_export]
macro_rules! visible {
    ($($text:expr),* $(,)?) => {
        concat!(
            "WITH my_space AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($2::jsonb)), ",
            "my_admin AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($3::jsonb)), ",
            "my_key AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($4::jsonb)), ",
            "locked AS MATERIALIZED (SELECT g.page FROM guard g WHERE g.kind = 'view' AND g.restriction NOT IN (SELECT id FROM my_key)) ",
            $($text),*
        )
    };
}

#[macro_export]
macro_rules! visible_with {
    ($($text:expr),* $(,)?) => {
        concat!(
            "WITH RECURSIVE my_space AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($2::jsonb)), ",
            "my_admin AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($3::jsonb)), ",
            "my_key AS MATERIALIZED (SELECT value::bigint AS id FROM jsonb_array_elements_text($4::jsonb)), ",
            "locked AS MATERIALIZED (SELECT g.page FROM guard g WHERE g.kind = 'view' AND g.restriction NOT IN (SELECT id FROM my_key)), ",
            $($text),*
        )
    };
}

#[macro_export]
macro_rules! sees {
    ($page:literal) => {
        concat!(
            "(",
            $page,
            ".space IN (SELECT id FROM my_space) AND (",
            $page,
            ".owner = $1 OR (",
            $page,
            ".published IS NOT NULL AND (",
            $page,
            ".space IN (SELECT id FROM my_admin) OR ",
            $page,
            ".id NOT IN (SELECT page FROM locked)))))"
        )
    };
}

#[macro_export]
macro_rules! may_see {
    () => {
        $crate::sees!("p")
    };
}

pub struct Access {
    pub actor: Actor,
    roles: BTreeMap<i64, Role>,
    keys: Vec<i64>,
    spaces_text: String,
    admin_text: String,
    keys_text: String,
}

pub struct PageAccess {
    pub page: WikiPage,
    pub role: Role,
}

fn ids(held: &[Held]) -> Vec<i64> {
    held.iter()
        .filter_map(|entry| entry.id.parse().ok())
        .collect()
}

impl Access {
    pub fn load() -> Result<Self> {
        let mut roles: BTreeMap<i64, Role> = BTreeMap::new();
        for held in accessible("space", "view")? {
            if let (Ok(id), Some(role)) = (held.id.parse(), Role::of(&held.actions)) {
                roles.insert(id, role);
            }
        }
        let open: Vec<(i64, i32)> = statement(
            "SELECT id, default_role FROM space WHERE default_role IS NOT NULL ORDER BY id LIMIT 5000",
        )
        .rows()?;
        for (id, rank) in open {
            let Some(role) = Role::from_rank(rank) else {
                continue;
            };
            let entry = roles.entry(id).or_insert(role);
            *entry = role.max(*entry);
        }
        let keys = ids(&accessible("restriction", "view")?);
        Self::with(me()?, roles, keys)
    }

    pub fn of_author(id: &str, name: &str, page: &WikiPage) -> Result<Self> {
        let guards: Vec<(Id,)> =
            statement("SELECT DISTINCT restriction FROM guard WHERE page = $1")
                .bind(page.id)
                .rows()?;
        let guards: Vec<Id> = guards.into_iter().map(|(guard,)| guard).collect();
        Self::in_space((id, name), page.space, &guards)
    }

    pub fn in_space((id, name): (&str, &str), space: Id, guards: &[Id]) -> Result<Self> {
        let person = [id.to_owned()];
        let item = Space::item(space);
        let mut role = None;
        for (found, action) in [
            (Role::View, "view"),
            (Role::Comment, "comment"),
            (Role::Edit, "edit"),
            (Role::Admin, "share"),
        ] {
            if !item.who_may(action, &person)?.is_empty() {
                role = Some(found);
            }
        }
        let open = Space::get(space)?.default_role;
        let role = role.max(open.and_then(Role::from_rank));
        let mut keys = Vec::new();
        for guard in guards {
            let holders = Restriction::item(*guard).who_may("view", &person)?;
            if !holders.is_empty() {
                keys.push(guard.get());
            }
        }
        let actor = Actor {
            id: id.to_owned(),
            name: name.to_owned(),
            language: None,
            time_zone: None,
            is_service: false,
            is_anonymous: false,
        };
        let roles = role.map(|role| (space.get(), role));
        Self::with(actor, roles.into_iter().collect(), keys)
    }

    fn with(actor: Actor, roles: BTreeMap<i64, Role>, keys: Vec<i64>) -> Result<Self> {
        let admin: Vec<i64> = roles
            .iter()
            .filter(|(_, role)| **role == Role::Admin)
            .map(|(id, _)| *id)
            .collect();
        Ok(Self {
            actor,
            spaces_text: to_string(&roles.keys().collect::<Vec<_>>())?,
            admin_text: to_string(&admin)?,
            keys_text: to_string(&keys)?,
            roles,
            keys,
        })
    }

    pub fn me(&self) -> &str {
        &self.actor.id
    }

    pub fn speaking(mut self, language: &str) -> Self {
        self.actor = speaking(self.actor, language);
        self
    }

    pub fn german(&self) -> bool {
        is_german(&self.actor)
    }

    pub fn ask(&self, text: &'static str) -> acloud::db::Statement {
        statement(text)
            .bind(self.actor.id.clone())
            .bind(self.spaces_text.clone())
            .bind(self.admin_text.clone())
            .bind(self.keys_text.clone())
    }

    pub fn space_ids(&self) -> &str {
        &self.spaces_text
    }

    pub fn role_in(&self, space: Id) -> Option<Role> {
        self.roles.get(&space.get()).copied()
    }

    pub fn require_space(&self, space: Id, need: Role) -> Result<Role> {
        match self.role_in(space) {
            None => Err(Error::not_found()),
            Some(role) if role < need => Err(Error::denied()),
            Some(role) => Ok(role),
        }
    }

    pub fn require_open_space(&self, space: Id, need: Role) -> Result<Role> {
        let role = self.require_space(space, need)?;
        let open: Option<(bool,)> =
            statement("SELECT archived_at IS NULL FROM space WHERE id = $1")
                .bind(space)
                .one()?;
        match open {
            Some((true,)) => Ok(role),
            Some(_) => Err(refuse(
                "The space is archived",
                "Der Bereich ist archiviert",
            )),
            None => Err(Error::not_found()),
        }
    }

    pub fn page_role(&self, page: &WikiPage) -> Result<Option<Role>> {
        let Some(role) = self.role_in(page.space) else {
            return Ok(None);
        };
        let is_owner = page.owner == self.actor.id;
        if page.published.is_none() && !is_owner {
            return Ok(None);
        }
        if role == Role::Admin || is_owner {
            return Ok(Some(role));
        }
        let guards: Vec<(i64, String)> =
            statement("SELECT restriction, kind FROM guard WHERE page = $1")
                .bind(page.id)
                .rows()?;
        let locked = |kind: &str| {
            guards
                .iter()
                .any(|(id, found)| found == kind && !self.keys.contains(id))
        };
        if locked("view") {
            return Ok(None);
        }
        let ceiling = if locked("edit") { Role::Comment } else { role };
        Ok(Some(role.min(ceiling)))
    }

    pub fn page(&self, id: Id, need: Role) -> Result<PageAccess> {
        let page = WikiPage::get(id)?;
        let role = self.page_role(&page)?.ok_or_else(Error::not_found)?;
        if role < need {
            return Err(Error::denied());
        }
        Ok(PageAccess { page, role })
    }

    pub fn editable(&self, id: Id) -> Result<PageAccess> {
        let found = self.page(id, Role::Edit)?;
        found.require_current()?;
        self.require_open_space(found.page.space, Role::Edit)?;
        Ok(found)
    }
}

impl PageAccess {
    pub fn require_current(&self) -> Result<()> {
        if self.page.state == "current" {
            return Ok(());
        }
        Err(refuse(
            "The page is archived or in the trash",
            "Die Seite ist archiviert oder im Papierkorb",
        ))
    }
}
