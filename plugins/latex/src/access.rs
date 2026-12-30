use acloud::db::statement;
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
            Self::Edit => &["view", "comment", "edit", "share"],
            Self::Owner => &["view", "comment", "edit", "delete", "share"],
        }
    }

    pub fn of(actions: &[String]) -> Option<Self> {
        let has = |name: &str| actions.iter().any(|action| action == name);
        let named = [
            (Self::Owner, "delete"),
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
    let mut held = any(id, need)?;
    if held.project.trashed_at.is_some() && need > Role::View {
        return Err(refuse(
            "The project is in the trash",
            "Das Projekt ist im Papierkorb",
        ));
    }
    if held.role == Role::Owner && held.project.owner != held.me && need > Role::View {
        belongs_to(id, &held.me)?;
        held.project.owner.clone_from(&held.me);
    }
    Ok(held)
}

pub fn belongs_to(project: Id, person: &str) -> Result<()> {
    statement("UPDATE project SET owner = $2 WHERE id = $1")
        .bind(project)
        .bind(person.to_owned())
        .execute()?;
    acloud::live::changed(Subject::new("project", project))
}
