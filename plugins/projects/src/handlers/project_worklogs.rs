use acloud_api::WorklogRequest;
use acloud_core::Cloud;
use axum::body::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::calendar_views::parse_body;
use crate::support::project_views::{Ability, guard_issue};

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<StatusCode> {
    let input: WorklogRequest = parse_body(&body)?;
    guard_issue(&cloud, &account, id, Ability::Edit).await?;
    cloud
        .projects
        .add_worklog(
            account.user.id,
            id,
            input.minutes,
            input.worked_on.as_deref(),
            &input.note,
        )
        .await?;

    Ok(StatusCode::CREATED)
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.delete_worklog(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
