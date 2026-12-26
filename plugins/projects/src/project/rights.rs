use acloud::http::Json;
use acloud::prelude::*;

use crate::access::{self, Level};
use crate::fail;
use crate::tables::Project;

#[derive(Clone, Copy)]
pub enum Right {
    Comment,
    Sprints,
    Archive,
    Remove,
}

#[acloud::data]
#[derive(Clone, Copy)]
#[serde(default)]
pub struct Rights {
    pub comment: i32,
    pub sprints: i32,
    pub archive: i32,
    pub remove: i32,
}

impl Default for Rights {
    fn default() -> Self {
        Self {
            comment: Level::Member as i32,
            sprints: Level::Admin as i32,
            archive: Level::Admin as i32,
            remove: Level::Admin as i32,
        }
    }
}

impl Rights {
    pub fn of(project: &Project) -> Self {
        project
            .rights
            .as_ref()
            .map(|held| held.0)
            .unwrap_or_default()
    }

    pub fn checked(self) -> Result<Json<Self>> {
        let fits = (1..=3).contains(&self.comment)
            && [self.sprints, self.archive, self.remove]
                .iter()
                .all(|level| (2..=3).contains(level));
        if !fits {
            return Err(fail::invalid(
                "This role cannot have this right.",
                "Diese Rolle kann dieses Recht nicht haben.",
            ));
        }
        Ok(Json(self))
    }

    fn least(self, right: Right) -> Level {
        let level = match right {
            Right::Comment => self.comment,
            Right::Sprints => self.sprints,
            Right::Archive => self.archive,
            Right::Remove => self.remove,
        };
        match level {
            1 => Level::Viewer,
            2 => Level::Member,
            _ => Level::Admin,
        }
    }
}

pub fn require(project: &Project, right: Right) -> Result<Level> {
    access::require(project.id.get(), Rights::of(project).least(right))
}
