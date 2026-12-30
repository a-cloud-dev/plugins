use acloud::prelude::*;

#[data]
pub struct ProjectWork {
    pub project: Id,
}

#[acloud::jobs]
pub mod jobs {
    use acloud::prelude::*;

    use super::ProjectWork;
    use crate::{index, tidying};

    #[job]
    fn index_project(work: ProjectWork) -> Result<()> {
        index::follow(work.project)
    }

    #[job(daily = "03:40")]
    fn tidy() -> Result<()> {
        tidying::ask_all()
    }

    #[job]
    fn tidy_project(work: ProjectWork) -> Result<()> {
        tidying::thin(work.project)
    }

    #[job]
    fn release_files() -> Result<()> {
        tidying::release()
    }
}
