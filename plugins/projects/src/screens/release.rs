use acloud::pages::{Answer, show};
use acloud::prelude::*;

use super::tools::{Names, names_in};
use super::{Frame, followed, frame};
use crate::access::Level;
use crate::planning::release_hub::{self, ReleaseHub};
use crate::project::directory::{self, ProjectView, resolve};
use crate::project::members::{self, Person};

#[acloud::view]
pub struct ProjectRelease {
    pub frame: Frame,
    pub project: ProjectView,
    pub hub: ReleaseHub,
    pub names: Names,
    pub others: Vec<OtherRelease>,
    pub people: Vec<Person>,
}

#[acloud::data]
pub struct OtherRelease {
    pub id: i64,
    pub name: String,
}

fn others(project: i64, id: i64) -> Result<Vec<OtherRelease>> {
    let versions = crate::project::config::versions(&[project])?;
    Ok(versions
        .into_iter()
        .filter(|version| version.id.get() != id && !version.released && !version.archived)
        .map(|version| OtherRelease {
            id: version.id.get(),
            name: version.name,
        })
        .collect())
}

fn show_release(project: &str, id: i64) -> Result<Answer> {
    let project = resolve(project)?;
    let screen = show(&ProjectRelease {
        frame: frame()?,
        project: directory::view(project)?,
        hub: release_hub::show(project, id)?,
        names: names_in(&[project])?,
        others: others(project, id)?,
        people: members::people_who_may(project, "", Level::Member)?,
    })?;
    Ok(followed(screen, &[project]))
}

#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::Answer;
    use acloud::prelude::*;

    use crate::once;

    #[get("/{project}/releases/{id}", read_only)]
    fn show_release(project: String, id: i64) -> Result<Answer> {
        once::during(|| super::show_release(&project, id))
    }
}
