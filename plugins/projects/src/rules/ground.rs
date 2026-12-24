use crate::issue::Loaded;
use crate::tables::{Issue, Project};

#[derive(Clone, Copy)]
pub struct Ground<'a> {
    pub project: &'a Project,
    pub issue: Option<&'a Issue>,
}

impl<'a> From<&'a Loaded> for Ground<'a> {
    fn from(loaded: &'a Loaded) -> Self {
        Self {
            project: &loaded.project,
            issue: Some(&loaded.issue),
        }
    }
}

impl<'a> From<&'a Project> for Ground<'a> {
    fn from(project: &'a Project) -> Self {
        Self {
            project,
            issue: None,
        }
    }
}
