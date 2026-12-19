use acloud_api::{
    CompleteSprintRequest, IssueFilterShareView, IssueFilterView, IssueHitView, IssueSearchHits,
    SaveFilterRequest, ShareFilterRequest, SprintView, StartSprintRequest, UpdateSprintRequest,
};
use acloud_core::Cloud;
use acloud_core::projects::SprintStart;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::calendar_views::{convert, parse_body};

#[laravel::query]
pub struct Quick {
    #[default]
    q: String,
    limit: Option<u32>,
}

#[laravel::query]
pub struct One {
    id: Option<i64>,
}

pub async fn quick(
    Authenticated(account): Authenticated<Account>,
    Query(term): Query<Quick>,
    cloud: Inject<Cloud>,
) -> Result<Json<IssueSearchHits>> {
    let limit = usize::try_from(term.limit.unwrap_or(8)).unwrap_or(8);
    let found = cloud
        .projects
        .quick_search(account.user.id, &term.q, limit)
        .await?;
    let issues: Vec<IssueHitView> = convert(&found)?;

    Ok(Json(IssueSearchHits { issues }))
}

pub async fn read_notices(
    Authenticated(account): Authenticated<Account>,
    Query(one): Query<One>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.read_notices(account.user.id, one.id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn rename_sprint(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<SprintView>> {
    let input: UpdateSprintRequest = parse_body(&body)?;
    let sprint = cloud
        .projects
        .rename_sprint(account.user.id, id, &input.name, &input.goal)
        .await?;

    Ok(Json(convert(&sprint)?))
}

pub async fn start_sprint(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<SprintView>> {
    let input: StartSprintRequest = parse_body(&body)?;
    let start: SprintStart = convert(&input)?;

    Ok(Json(convert(
        &cloud
            .projects
            .start_sprint(account.user.id, id, &start)
            .await?,
    )?))
}

pub async fn complete_sprint(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<SprintView>> {
    let input: CompleteSprintRequest = parse_body(&body)?;
    let done = cloud
        .projects
        .complete_sprint(account.user.id, id, input.move_to)
        .await?;

    Ok(Json(convert(&done)?))
}

pub async fn delete_sprint(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.delete_sprint(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_filter(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<IssueFilterView>)> {
    let input: SaveFilterRequest = parse_body(&body)?;
    let saved = cloud
        .projects
        .save_filter(account.user.id, None, &input.name, &input.query)
        .await?;

    Ok((StatusCode::CREATED, Json(convert(&saved)?)))
}

pub async fn update_filter(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<IssueFilterView>> {
    let input: SaveFilterRequest = parse_body(&body)?;
    let saved = cloud
        .projects
        .save_filter(account.user.id, Some(id), &input.name, &input.query)
        .await?;

    Ok(Json(convert(&saved)?))
}

pub async fn delete_filter(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.delete_filter(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn filter_shares(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<IssueFilterShareView>>> {
    Ok(Json(convert(
        &cloud.projects.filter_shares(account.user.id, id).await?,
    )?))
}

pub async fn share_filter(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<Json<Vec<IssueFilterShareView>>> {
    let input: ShareFilterRequest = parse_body(&body)?;
    let me = account.user.id;
    cloud
        .projects
        .share_filter(me, id, input.user_id, input.group_id)
        .await?;

    Ok(Json(convert(&cloud.projects.filter_shares(me, id).await?)?))
}

pub async fn unshare_filter(
    Authenticated(account): Authenticated<Account>,
    Params((id, share)): Params<(i64, i64)>,
    cloud: Inject<Cloud>,
) -> Result<Json<Vec<IssueFilterShareView>>> {
    let me = account.user.id;
    cloud.projects.unshare_filter(me, id, share).await?;

    Ok(Json(convert(&cloud.projects.filter_shares(me, id).await?)?))
}
