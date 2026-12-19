use acloud_api::{GadgetDataView, GadgetView, NewGadgetRequest};
use acloud_core::Cloud;
use axum::body::Bytes;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::calendar_views::{convert, parse_body};
use crate::support::project_views::sidebar;

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let me = account.user.id;
    let gadgets: Vec<GadgetDataView> = convert(&cloud.projects.dashboard(me).await?)?;
    let (projects, filters) = sidebar(&cloud, me).await?;

    Ok(inertia::render(
        "projects/Dashboard",
        props! { gadgets, projects, filters },
    ))
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    body: Bytes,
) -> Result<(StatusCode, Json<GadgetView>)> {
    let input: NewGadgetRequest = parse_body(&body)?;
    let gadget = cloud
        .projects
        .add_gadget(
            account.user.id,
            &input.title,
            &input.kind,
            &input.query,
            input.group_by.as_deref(),
        )
        .await?;

    Ok((StatusCode::CREATED, Json(convert(&gadget)?)))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    cloud.projects.delete_gadget(account.user.id, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
