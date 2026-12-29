use acloud::prelude::*;

use crate::language::refuse;
use crate::tables::Project;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    View,
    Comment,
    Edit,
    Owner,
}

impl Role {
    pub fn actions(self) -> &'static [&'static str] {
        match self {
            Self::View => &["view"],
            Self::Comment => &["view", "comment"],
            Self::Edit => &["view", "comment", "edit"],
            Self::Owner => &["view", "comment", "edit", "delete", "share"],
        }
    }

    pub fn of(actions: &[String]) -> Option<Self> {
        let has = |name: &str| actions.iter().any(|action| action == name);
        let named = [
            (Self::Owner, "share"),
            (Self::Edit, "edit"),
            (Self::Comment, "comment"),
            (Self::View, "view"),
        ];
        let found = named.into_iter().find(|(_, action)| has(action));
        found.map(|(role, _)| role)
    }
}

pub struct Held {
    pub project: Project,
    pub role: Role,
    pub me: String,
}

pub fn any(id: Id, need: Role) -> Result<Held> {
    let actions = Project::item(id).my_actions()?;
    let role = Role::of(&actions).ok_or_else(Error::not_found)?;
    if role < need {
        return Err(Error::denied());
    }
    Ok(Held {
        project: Project::get(id)?,
        role,
        me: me()?.id,
    })
}

pub fn current(id: Id, need: Role) -> Result<Held> {
    let held = any(id, need)?;
    if held.project.trashed_at.is_some() && need > Role::View {
        return Err(refuse(
            "The project is in the trash",
            "Das Projekt ist im Papierkorb",
        ));
    }
    Ok(held)
}
