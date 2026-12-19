use acloud_api::{
    BacklogView, BoardView, EpicProgress, IssuePage, IssueRowView, ProjectReportView, ReleaseView,
};
use acloud_core::Cloud;
use acloud_core::projects::Search;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::http::handlers::projects_pages::{Listing, PAGE_SIZE};
use crate::support::Account;
use crate::support::calendar_views::convert;
use crate::support::project_views::frame;

#[laravel::query]
pub struct Panel {
    issue: Option<String>,
}

#[laravel::query]
pub struct Range {
    sprint: Option<i64>,
    days: Option<i64>,
}

pub async fn board(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    Query(panel): Query<Panel>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, panel.issue.as_deref()).await?;
    let board: BoardView = convert(&cloud.projects.board(me, f.project.id).await?)?;

    Ok(inertia::render(
        "projects/Board",
        props! { project => f.project, config => f.config, issue => f.issue, projects => f.projects, filters => f.filters, board },
    ))
}

pub async fn backlog(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    Query(panel): Query<Panel>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, panel.issue.as_deref()).await?;
    let backlog: BacklogView = convert(&cloud.projects.backlog(me, f.project.id).await?)?;

    Ok(inertia::render(
        "projects/Backlog",
        props! { project => f.project, config => f.config, issue => f.issue, projects => f.projects, filters => f.filters, backlog },
    ))
}

pub async fn list(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    Query(listing): Query<Listing>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, listing.issue.as_deref()).await?;
    let scoped = if listing.q.trim().is_empty() {
        format!("project = {}", f.project.key)
    } else {
        format!("project = {} AND ({})", f.project.key, listing.q)
    };
    let found = cloud
        .projects
        .search(
            me,
            &Search {
                query: &scoped,
                offset: usize::try_from(listing.offset).unwrap_or(0),
                limit: PAGE_SIZE,
            },
        )
        .await;
    let (result, error): (IssuePage, Option<String>) = match found {
        Ok(page) => (convert(&page)?, None),
        Err(acloud_core::Error::Invalid { reason, .. }) => (
            IssuePage {
                issues: Vec::new(),
                total: 0,
            },
            Some(reason),
        ),
        Err(other) => return Err(other.into()),
    };
    let query = listing.q;

    Ok(inertia::render(
        "projects/List",
        props! { project => f.project, config => f.config, issue => f.issue, projects => f.projects, filters => f.filters, result, query, error },
    ))
}

pub async fn issue(
    Authenticated(account): Authenticated<Account>,
    Params((reference, key)): Params<(String, String)>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, Some(&key)).await?;
    let Some(issue) = f.issue else {
        return Err(acloud_core::Error::NotFound.into());
    };

    Ok(inertia::render(
        "projects/Issue",
        props! { project => f.project, config => f.config, issue, projects => f.projects, filters => f.filters },
    ))
}

pub async fn roadmap(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    Query(panel): Query<Panel>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, panel.issue.as_deref()).await?;
    let epics: Vec<IssueRowView> = convert(&cloud.projects.roadmap(me, f.project.id).await?)?;
    let progress: Vec<EpicProgress> = cloud
        .projects
        .epic_progress(me, f.project.id)
        .await?
        .into_iter()
        .map(|(epic_id, total, done)| EpicProgress {
            epic_id,
            total,
            done,
        })
        .collect();

    Ok(inertia::render(
        "projects/Roadmap",
        props! { project => f.project, config => f.config, issue => f.issue, projects => f.projects, filters => f.filters, epics, progress },
    ))
}

pub async fn reports(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    Query(range): Query<Range>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, None).await?;
    let report: ProjectReportView = convert(
        &cloud
            .projects
            .report(me, f.project.id, range.sprint, range.days.unwrap_or(30))
            .await?,
    )?;

    Ok(inertia::render(
        "projects/Reports",
        props! { project => f.project, config => f.config, projects => f.projects, filters => f.filters, report },
    ))
}

pub async fn releases(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, None).await?;
    let releases: Vec<ReleaseView> = convert(&cloud.projects.releases(me, f.project.id).await?)?;

    Ok(inertia::render(
        "projects/Releases",
        props! { project => f.project, config => f.config, projects => f.projects, filters => f.filters, releases },
    ))
}

pub async fn settings(
    Authenticated(account): Authenticated<Account>,
    Params(reference): Params<String>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let f = frame(&cloud, me, &reference, None).await?;

    Ok(inertia::render(
        "projects/Settings",
        props! { project => f.project, config => f.config, projects => f.projects, filters => f.filters },
    ))
}
