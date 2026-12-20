use acloud_api::{IssueNoticeView, IssuePage, ProjectView, ProjectWorkView};
use acloud_core::projects::Search;
use acloud_core::{Cloud, Error as CoreError};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::calendar_views::convert;
use crate::support::project_views::{issue_on_panel, sidebar};

pub const PAGE_SIZE: usize = 50;

#[laravel::query]
pub struct Listing {
    #[default]
    pub q: String,
    #[default]
    pub archived: bool,
    #[default]
    pub offset: u32,
    pub issue: Option<String>,
}

pub async fn work(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let work: ProjectWorkView = convert(&cloud.projects.work(me).await?)?;
    let (projects, filters) = sidebar(&cloud, me).await?;

    Ok(inertia::render(
        "projects/Work",
        props! { work, projects, filters },
    ))
}

pub async fn directory(
    Authenticated(account): Authenticated<Account>,
    Query(listing): Query<Listing>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let projects: Vec<ProjectView> = convert(
        &cloud
            .projects
            .directory(me, &listing.q, listing.archived)
            .await?,
    )?;
    let (_, filters) = sidebar(&cloud, me).await?;
    let (query, archived) = (listing.q, listing.archived);

    Ok(inertia::render(
        "projects/Directory",
        props! { projects, query, archived, filters },
    ))
}

pub async fn search(
    Authenticated(account): Authenticated<Account>,
    Query(listing): Query<Listing>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let found = cloud
        .projects
        .search(
            me,
            &Search {
                query: &listing.q,
                offset: usize::try_from(listing.offset).unwrap_or(0),
                limit: PAGE_SIZE,
            },
        )
        .await;
    let (page, error) = match found {
        Ok(page) => (page, None),
        Err(CoreError::Invalid { reason, .. }) => (
            acloud_core::projects::Page {
                issues: Vec::new(),
                total: 0,
            },
            Some(reason),
        ),
        Err(other) => return Err(other.into()),
    };
    let result: IssuePage = convert(&page)?;
    let issue = issue_on_panel(&cloud, me, listing.issue.as_deref()).await?;
    let (projects, filters) = sidebar(&cloud, me).await?;
    let query = listing.q;

    Ok(inertia::render(
        "projects/Search",
        props! { result, query, projects, filters, issue, error },
    ))
}

pub async fn notifications(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let notices: Vec<IssueNoticeView> = convert(&cloud.projects.notices(me).await?)?;
    let (projects, filters) = sidebar(&cloud, me).await?;

    Ok(inertia::render(
        "projects/Notifications",
        props! { notices, projects, filters },
    ))
}
