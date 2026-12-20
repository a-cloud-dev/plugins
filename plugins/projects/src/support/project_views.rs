use acloud_api::{IssueDetailView, IssueFilterView, ProjectConfigView, ProjectView};
use acloud_core::{Cloud, Error as CoreError};
use laravel::prelude::Authorizable;

use crate::policies::{ProjectAccess, ProjectPolicy};
use crate::support::Account;

use crate::http::Result;
use crate::support::calendar_views::convert;

pub struct Frame {
    pub project: ProjectView,
    pub config: ProjectConfigView,
    pub issue: Option<IssueDetailView>,
    pub projects: Vec<ProjectView>,
    pub filters: Vec<IssueFilterView>,
}

pub async fn resolve(cloud: &Cloud, user: i64, reference: &str) -> Result<i64> {
    if !reference.is_empty() && reference.bytes().all(|b| b.is_ascii_digit()) {
        let id: i64 = reference.parse().map_err(|_| CoreError::NotFound)?;
        cloud
            .projects
            .role(user, id)
            .await?
            .ok_or(CoreError::NotFound)?;
        return Ok(id);
    }
    Ok(cloud.projects.project_of_key(user, reference).await?)
}

pub async fn sidebar(cloud: &Cloud, user: i64) -> Result<(Vec<ProjectView>, Vec<IssueFilterView>)> {
    let (projects, filters) = tokio::try_join!(
        cloud.projects.directory(user, "", false),
        cloud.projects.filters(user),
    )?;
    Ok((convert(&projects)?, convert(&filters)?))
}

pub async fn issue_on_panel(
    cloud: &Cloud,
    user: i64,
    key: Option<&str>,
) -> Result<Option<IssueDetailView>> {
    let Some(key) = key.filter(|k| !k.is_empty()) else {
        return Ok(None);
    };
    let Ok(id) = cloud.projects.issue_by_key(user, key).await else {
        return Ok(None);
    };
    let detail = cloud.projects.issue(user, id).await?;
    cloud.projects.viewed(user, id).await?;
    Ok(Some(convert(&detail)?))
}

pub async fn frame(
    cloud: &Cloud,
    user: i64,
    reference: &str,
    panel: Option<&str>,
) -> Result<Frame> {
    let id = resolve(cloud, user, reference).await?;
    let project_fut = async { convert(&cloud.projects.project(user, id).await?) };
    let config_fut = async { convert(&cloud.projects.config(user, id).await?) };
    let (project, config, issue, (projects, filters)) = tokio::try_join!(
        project_fut,
        config_fut,
        issue_on_panel(cloud, user, panel),
        sidebar(cloud, user),
    )?;
    Ok(Frame {
        project,
        config,
        issue,
        projects,
        filters,
    })
}

#[derive(Clone, Copy)]
pub enum Ability {
    Edit,
    Administer,
}

pub async fn guard_project(
    cloud: &Cloud,
    account: &Account,
    project: i64,
    ability: Ability,
) -> Result<()> {
    let access = ProjectAccess::load(cloud, account.user.id, project).await?;
    match ability {
        Ability::Edit => account.authorize(ProjectPolicy::edit, &access).await?,
        Ability::Administer => {
            account
                .authorize(ProjectPolicy::administer, &access)
                .await?
        }
    }
    Ok(())
}

pub async fn guard_issue(
    cloud: &Cloud,
    account: &Account,
    issue: i64,
    ability: Ability,
) -> Result<()> {
    let project = cloud.projects.project_of_issue(issue).await?;
    guard_project(cloud, account, project, ability).await
}
